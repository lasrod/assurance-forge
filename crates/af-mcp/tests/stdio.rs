//! A scripted MCP client drives af-mcp over stdio (milestone 5, step 1;
//! MF1 to MF16): on both protocol revisions, the tool list and its schemas, the
//! allowed folders and the ways out of them refused, a case opened, a
//! finding filed and saved as the report beside it, which the core reads
//! back, a changed report not written over, and the resources and prompts.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

const LEGACY: &str = "2025-11-25";
const STATELESS: &str = "2026-07-28";

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
    /// The revision spoken: the handshake's, or metadata on each request.
    revision: &'static str,
}

impl Client {
    fn start(folders: &[&Path], revision: &'static str) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_af-mcp"));
        for folder in folders {
            command.arg("--allow").arg(folder);
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|error| panic!("setup: {error}"));
        let stdin = child.stdin.take().unwrap_or_else(|| panic!("stdin"));
        let stdout = BufReader::new(child.stdout.take().unwrap_or_else(|| panic!("stdout")));
        let mut client = Self {
            child,
            stdin,
            stdout,
            next: 0,
            revision,
        };
        if revision == LEGACY {
            let answer = client.send(
                "initialize",
                json!({
                    "protocolVersion": LEGACY,
                    "capabilities": {},
                    "clientInfo": { "name": "scripted", "version": "1.0.0" }
                }),
            );
            assert_eq!(answer["result"]["protocolVersion"], LEGACY, "{answer}");
            client.notify("notifications/initialized");
        }
        client
    }

    fn write(&mut self, message: &Value) {
        let line = format!("{message}\n");
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
            .unwrap_or_else(|error| panic!("write: {error}"));
    }

    fn notify(&mut self, method: &str) {
        self.write(&json!({ "jsonrpc": "2.0", "method": method }));
    }

    /// Sends `method` with `params`; the response to it, past any
    /// notification.
    fn send(&mut self, method: &str, mut params: Value) -> Value {
        self.next += 1;
        if self.revision == STATELESS {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": STATELESS,
                "io.modelcontextprotocol/clientInfo": { "name": "scripted", "version": "1.0.0" },
                "io.modelcontextprotocol/clientCapabilities": {}
            });
        }
        let id = self.next;
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            let read = self
                .stdout
                .read_line(&mut line)
                .unwrap_or_else(|error| panic!("read: {error}"));
            assert!(read > 0, "af-mcp closed its output");
            let message: Value =
                serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"));
            if message["id"] == id {
                return message;
            }
        }
    }

    /// A tool's result: its structured content, after checking that its
    /// text holds the same (done when 2); or a refusal, whose code and
    /// arguments are its text alone, as no output schema describes them.
    fn tool(&mut self, name: &str, arguments: Value) -> (bool, Value) {
        let answer = self.send(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        let result = &answer["result"];
        assert!(result.is_object(), "{name}: {answer}");
        let text = result["content"][0]["text"].as_str().unwrap_or_default();
        let said: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        let refused = result["isError"] == true;
        if refused {
            assert!(
                result.get("structuredContent").is_none(),
                "{name}: {answer}"
            );
            assert!(said["code"].is_string(), "{name}: {answer}");
            // Every refusal says what it means, for an agent has no
            // interface to word its code (MF15).
            assert!(said["meaning"].is_string(), "{name}: {answer}");
        } else {
            assert_eq!(said, result["structuredContent"], "{name}");
        }
        (refused, said)
    }

    fn answered(&mut self, name: &str, arguments: Value) -> Value {
        let (refused, value) = self.tool(name, arguments);
        assert!(!refused, "{name}: {value}");
        value
    }

    fn refused(&mut self, name: &str, arguments: Value) -> (String, Vec<String>) {
        let (refused, value) = self.tool(name, arguments);
        assert!(refused, "{name} answered: {value}");
        (
            value["code"].as_str().unwrap_or_default().to_owned(),
            value["arguments"]
                .as_array()
                .map(|all| {
                    all.iter()
                        .filter_map(|each| each.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
        )
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A scratch folder for one test, with `cases` copied into it from the
/// samples.
fn scratch(test: &str, cases: &[&str]) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("af-mcp-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
    for case in cases {
        let from =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../testdata/sacm/{case}"));
        std::fs::copy(&from, folder.join(case)).unwrap_or_else(|error| panic!("setup: {error}"));
    }
    folder
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[test]
fn both_revisions_list_the_tools_with_their_schemas() {
    for revision in [LEGACY, STATELESS] {
        let mut client = Client::start(&[], revision);
        let listed = client.send("tools/list", json!({}));
        let tools = listed["result"]["tools"]
            .as_array()
            .cloned()
            .unwrap_or_else(|| panic!("{revision}: {listed}"));
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        assert_eq!(
            names,
            [
                "status",
                "cases",
                "open_case",
                "case_overview",
                "element",
                "argument_tree",
                "problems",
                "review",
                "guidelines",
                "review_packet",
                "file_finding",
                "mark_nothing_found",
                "save_review",
                "propose"
            ],
            "{revision}"
        );
        for tool in &tools {
            assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
            assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{tool}");
            assert_eq!(tool["outputSchema"]["type"], "object", "{tool}");
            let read_only = tool["annotations"]["readOnlyHint"] == true;
            let writes = [
                "open_case",
                "file_finding",
                "mark_nothing_found",
                "save_review",
                "propose",
            ];
            assert_eq!(
                read_only,
                !writes.contains(&tool["name"].as_str().unwrap_or_default()),
                "{tool}"
            );
        }
        // Nothing allowed: it answers where it is, and opens nothing (MF3).
        let status = client.answered("status", json!({}));
        assert_eq!(status["mode"], "none");
        assert_eq!(status["allowed_folders"], 0);
        assert_eq!(client.refused("cases", json!({})).0, "AF-MCP-002");
        assert_eq!(
            client
                .refused("open_case", json!({ "path": "case.sacm.xmi" }))
                .0,
            "AF-MCP-002"
        );
        assert_eq!(client.refused("case_overview", json!({})).0, "AF-MCP-001");
    }
}

#[test]
fn arguments_are_read_strictly_and_a_tool_there_is_not_is_an_error() {
    let mut client = Client::start(&[], STATELESS);
    assert_eq!(
        client.refused("status", json!({ "verbose": true })),
        ("AF-MCP-011".to_owned(), vec!["verbose".to_owned()])
    );
    assert_eq!(
        client.refused("argument_tree", json!({ "limit": "ten" })),
        ("AF-MCP-011".to_owned(), vec!["limit".to_owned()])
    );
    assert_eq!(
        client.refused("open_case", json!({})),
        ("AF-MCP-011".to_owned(), vec!["path".to_owned()])
    );
    // A proposal is read strictly, then refused on a file: it needs the
    // application (MF7, DL9).
    assert_eq!(
        client.refused("propose", json!({})),
        ("AF-MCP-011".to_owned(), vec!["commands".to_owned()])
    );
    assert_eq!(
        client
            .refused(
                "propose",
                json!({ "commands": [{ "command": "remove", "element": "G2" }], "state": "x" })
            )
            .0,
        "AF-MCP-008"
    );
    let unknown = client.send(
        "tools/call",
        json!({ "name": "delete_case", "arguments": {} }),
    );
    assert_eq!(unknown["error"]["code"], -32602, "{unknown}");
    assert_eq!(unknown["error"]["data"]["code"], "AF-MCP-011");
}

#[test]
fn a_path_out_of_the_allowed_folders_is_refused() {
    let allowed = scratch("allowed", &["prechecks.sacm.xmi"]);
    let other = scratch("other", &["sample.sacm.xmi"]);
    let mut client = Client::start(&[&allowed], LEGACY);
    let outside = other.join("sample.sacm.xmi");
    assert_eq!(
        client
            .refused("open_case", json!({ "path": text(&outside) }))
            .0,
        "AF-MCP-002"
    );
    // `..` is taken out before the folder is checked.
    let up = allowed
        .join("..")
        .join(other.file_name().unwrap_or_default())
        .join("sample.sacm.xmi");
    assert_eq!(
        client.refused("open_case", json!({ "path": text(&up) })).0,
        "AF-MCP-002"
    );
    assert_eq!(
        client
            .refused("open_case", json!({ "path": "../sample.sacm.xmi" }))
            .0,
        "AF-MCP-002"
    );
    // A link out of an allowed folder is followed, and refused. Making one
    // needs a right Windows gives only some users; without it, this part
    // is skipped.
    let link = allowed.join("linked.sacm.xmi");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&outside, &link).is_ok();
    if linked {
        assert_eq!(
            client
                .refused("open_case", json!({ "path": text(&link) }))
                .0,
            "AF-MCP-002"
        );
        let cases = client.answered("cases", json!({}));
        assert!(!cases["cases"].to_string().contains("linked"), "{cases}");
    } else {
        eprintln!("no symbolic link made: that part is skipped");
    }
    // Inside, a file not there cannot be read: the folder is allowed.
    assert_eq!(
        client
            .refused("open_case", json!({ "path": "missing.sacm.xmi" }))
            .0,
        "AF-MCP-003"
    );
    // Inside, it opens, by its path or relative to the folder.
    let opened = client.answered("open_case", json!({ "path": "prechecks.sacm.xmi" }));
    assert_eq!(opened["of"]["case"], "prechecks.sacm.xmi");
    let cases = client.answered("cases", json!({}));
    assert_eq!(cases["cases"].as_array().map(Vec::len), Some(1), "{cases}");
    assert_eq!(cases["more"], false);
    let _ = std::fs::remove_dir_all(&allowed);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn a_finding_is_saved_beside_the_case_and_read_back() {
    let folder = scratch("review", &["prechecks.sacm.xmi"]);
    let case = folder.join("prechecks.sacm.xmi");
    let report = folder.join("prechecks.review.json");
    let original = std::fs::read(&case).unwrap_or_default();
    let mut client = Client::start(&[&folder], STATELESS);
    let cases = client.answered("cases", json!({}));
    let listed = cases["cases"][0].as_str().unwrap_or_default().to_owned();
    assert!(listed.ends_with("prechecks.sacm.xmi"), "{cases}");
    let opened = client.answered("open_case", json!({ "path": listed }));
    assert_eq!(opened["review"], Value::Null);
    assert_eq!(client.answered("status", json!({}))["mode"], "file");

    // Each problem says what its code means (MF15), and the outline what
    // each node says (MF16).
    let problems = client.answered("problems", json!({}));
    let rows = problems["rows"].as_array().cloned().unwrap_or_default();
    assert!(!rows.is_empty(), "{problems}");
    assert!(
        rows.iter().all(|row| row["meaning"].is_string()),
        "{problems}"
    );
    let tree = client.answered("argument_tree", json!({}));
    assert!(tree["rows"][0]["text"].is_string(), "{tree}");

    let packet = client.answered("review_packet", json!({ "node": "G3" }));
    // Each guideline by what a reviewer cites it by, small enough for a
    // client to show (MF14).
    assert!(packet.to_string().len() < 64_000);
    assert!(packet["packet"]["guidelines"][0]["short_rule"].is_string());
    assert!(packet["packet"]["guidelines"][0].get("rationale").is_none());
    let reference = packet["packet_ref"].as_str().unwrap_or_default().to_owned();
    let pass = &packet["packet"]["passes"][0];
    let guideline = pass["guideline_ids"][0]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let filed = client.answered(
        "file_finding",
        json!({
            "packet": reference,
            "pass": pass["id"],
            "guidelines": [guideline],
            "problem": "Vague."
        }),
    );
    assert_eq!(filed["finding"], "F1", "{filed}");
    // A finding not saved is not dropped by opening a case over it.
    assert_eq!(
        client
            .refused("open_case", json!({ "path": "prechecks.sacm.xmi" }))
            .0,
        "AF-MCP-016"
    );
    let saved = client.answered("save_review", json!({}));
    assert_eq!(saved["report"], "prechecks.review.json");

    // The case was not written; the report names the client (MF8).
    assert_eq!(std::fs::read(&case).unwrap_or_default(), original);
    let written: Value =
        serde_json::from_slice(&std::fs::read(&report).unwrap_or_default()).unwrap_or_default();
    assert_eq!(written["findings"][0]["client"], "scripted", "{written}");

    // The application reads it back (done when 3).
    let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
    assert!(matches!(
        core.open(&original),
        af_api::contract::OpenResult::Opened { .. }
    ));
    assert!(matches!(
        core.open_review(&std::fs::read(&report).unwrap_or_default(), 1.0),
        af_api::contract::ReviewOpened::Opened { findings: 1, .. }
    ));

    // Changed since it was read: not written over (AF-MCP-010).
    let theirs = std::fs::read(&report).unwrap_or_default();
    let mut changed = theirs.clone();
    changed.push(b'\n');
    assert!(std::fs::write(&report, &changed).is_ok());
    assert_eq!(
        client.refused("save_review", json!({})),
        (
            "AF-MCP-010".to_owned(),
            vec!["prechecks.review.json".to_owned()]
        )
    );
    assert_eq!(std::fs::read(&report).unwrap_or_default(), changed);
    drop(client);

    // Another session opens the review so far with the case (MF4), and
    // what it read before is not what this one reads (MF13).
    let mut again = Client::start(&[&folder], LEGACY);
    let opened = again.answered("open_case", json!({ "path": "prechecks.sacm.xmi" }));
    assert_eq!(opened["review"], "prechecks.review.json");
    let review = again.answered("review", json!({}));
    assert_eq!(review["findings"][0]["client"], "scripted", "{review}");
    assert_eq!(
        again
            .refused(
                "file_finding",
                json!({
                    "packet": reference,
                    "pass": pass["id"],
                    "guidelines": [guideline],
                    "problem": "Again."
                })
            )
            .0,
        "AF-MCP-006"
    );
    // Read again, it files; the client is named on the handshake's revision
    // too.
    let packet = again.answered("review_packet", json!({ "node": "G3" }));
    let filed = again.answered(
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guidelines": [guideline],
            "problem": "Again."
        }),
    );
    assert_eq!(filed["finding"], "F2", "{filed}");
    let review = again.answered("review", json!({}));
    assert_eq!(review["findings"][1]["client"], "scripted", "{review}");
    // Asked to, it opens the case again, and the finding not saved goes.
    let reopened = again.answered(
        "open_case",
        json!({ "path": "prechecks.sacm.xmi", "discard_review": true }),
    );
    assert_eq!(reopened["review"], "prechecks.review.json");
    let review = again.answered("review", json!({}));
    assert_eq!(
        review["findings"].as_array().map(Vec::len),
        Some(1),
        "{review}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_cases_report_is_beside_the_name_it_was_opened_by() {
    let folder = scratch("linked", &["prechecks.sacm.xmi"]);
    let inner = folder.join("archive");
    assert!(std::fs::create_dir_all(&inner).is_ok());
    let target = inner.join("prechecks-v3.sacm.xmi");
    assert!(std::fs::rename(folder.join("prechecks.sacm.xmi"), &target).is_ok());
    let link = folder.join("brake.sacm.xmi");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&target, &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&target, &link).is_ok();
    if !linked {
        eprintln!("no symbolic link made: skipped");
        let _ = std::fs::remove_dir_all(&folder);
        return;
    }
    let mut client = Client::start(&[&folder], STATELESS);
    let cases = client.answered("cases", json!({}));
    assert!(
        cases["cases"].to_string().contains("brake.sacm.xmi"),
        "{cases}"
    );
    let opened = client.answered("open_case", json!({ "path": "brake.sacm.xmi" }));
    assert_eq!(opened["of"]["case"], "brake.sacm.xmi");
    let saved = client.answered("save_review", json!({}));
    // Where the desktop looks, opening the link (RR7).
    assert_eq!(saved["report"], "brake.review.json");
    assert!(folder.join("brake.review.json").is_file());
    assert!(!inner.join("prechecks-v3.review.json").exists());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_report_that_cannot_be_read_refuses_the_case() {
    let folder = scratch("unreadable-report", &["prechecks.sacm.xmi"]);
    // A folder where the report would be: there, and not readable as one.
    assert!(std::fs::create_dir_all(folder.join("prechecks.review.json")).is_ok());
    let mut client = Client::start(&[&folder], LEGACY);
    assert_eq!(
        client
            .refused("open_case", json!({ "path": "prechecks.sacm.xmi" }))
            .0,
        "AF-MCP-003"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_report_that_does_not_open_refuses_the_case() {
    let folder = scratch("bad-report", &["prechecks.sacm.xmi"]);
    let report = folder.join("prechecks.review.json");
    assert!(std::fs::write(&report, b"{}").is_ok());
    let mut client = Client::start(&[&folder], LEGACY);
    let (code, _) = client.refused("open_case", json!({ "path": "prechecks.sacm.xmi" }));
    assert!(code.starts_with("AF-REPORT-"), "{code}");
    assert_eq!(client.answered("status", json!({}))["mode"], "none");
    assert_eq!(std::fs::read(&report).unwrap_or_default(), b"{}");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_catalogue_is_served_and_the_method_given_as_prompts() {
    for revision in [LEGACY, STATELESS] {
        let mut client = Client::start(&[], revision);
        let listed = client.send("resources/list", json!({}));
        assert_eq!(
            listed["result"]["resources"][0]["uri"], "sccg://catalogue",
            "{listed}"
        );
        let templates = client.send("resources/templates/list", json!({}));
        assert_eq!(
            templates["result"]["resourceTemplates"]
                .as_array()
                .map(Vec::len),
            Some(2),
            "{templates}"
        );
        let catalogue = client.send("resources/read", json!({ "uri": "sccg://catalogue" }));
        let whole: Value = serde_json::from_str(
            catalogue["result"]["contents"][0]["text"]
                .as_str()
                .unwrap_or_default(),
        )
        .unwrap_or_default();
        let id = whole["guidelines"][0]["id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert!(!id.is_empty(), "{revision}");
        let one = client.send(
            "resources/read",
            json!({ "uri": format!("sccg://guideline/{id}") }),
        );
        let guideline: Value = serde_json::from_str(
            one["result"]["contents"][0]["text"]
                .as_str()
                .unwrap_or_default(),
        )
        .unwrap_or_default();
        assert_eq!(guideline["id"], id.as_str());
        let missing = client.send("resources/read", json!({ "uri": "sccg://guideline/none" }));
        assert_eq!(
            missing["error"]["data"]["code"], "AF-REVIEW-003",
            "{missing}"
        );
        assert!(missing["error"]["data"]["meaning"].is_string(), "{missing}");
        // The catalogue's guidelines as a tool, before a case is open:
        // short, or whole by id.
        let short = client.answered("guidelines", json!({}));
        assert_eq!(short["whole"], false);
        assert!(short.to_string().len() < 64_000);
        let one = client.answered("guidelines", json!({ "ids": [id] }));
        assert_eq!(one["whole"], true);
        assert!(one["guidelines"][0]["rationale"].is_string(), "{one}");

        let prompts = client.send("prompts/list", json!({}));
        assert_eq!(
            prompts["result"]["prompts"][0]["name"], "review_node",
            "{prompts}"
        );
        assert_eq!(
            prompts["result"]["prompts"][0]["arguments"][0]["name"],
            "node"
        );
        let prompt = client.send(
            "prompts/get",
            json!({ "name": "review_node", "arguments": { "node": "G3" } }),
        );
        let said = prompt["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap_or_default();
        assert!(
            said.contains("node G3 ") && !said.contains("{node}"),
            "{prompt}"
        );
        let without = client.send("prompts/get", json!({ "name": "review_node" }));
        assert_eq!(
            without["error"]["data"]["arguments"][0], "node",
            "{without}"
        );
    }
}

#[test]
fn a_libsacm_problem_says_its_templates_words() {
    let folder = scratch("sacm-words", &["sample.sacm.xmi"]);
    let mut client = Client::start(&[&folder], STATELESS);
    client.answered("open_case", json!({ "path": "sample.sacm.xmi" }));
    let problems = client.answered("problems", json!({ "source": ["sacm"] }));
    let row = &problems["rows"][0];
    assert_eq!(row["template"], "SACM-MULT-001/too-many", "{problems}");
    let said = row["meaning"].as_str().unwrap_or_default();
    // The code's meaning, then libSACM's pattern, filled by the arguments.
    assert!(said.starts_with("An element has more or fewer"), "{said}");
    assert!(
        said.contains("In libSACM's words: {class} {id:?} has {count}"),
        "{said}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}
