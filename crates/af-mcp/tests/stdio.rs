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
        Self::start_in(folders, revision, None)
    }

    /// af-mcp looking for applications in `instances`; with none, in a
    /// folder that is not there, so an application running here is not
    /// found by the tests.
    fn start_in(folders: &[&Path], revision: &'static str, instances: Option<&Path>) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_af-mcp"));
        for folder in folders {
            command.arg("--allow").arg(folder);
        }
        let nowhere = std::env::temp_dir().join("af-mcp-tests-no-applications");
        command.env(af_link::INSTANCES_VARIABLE, instances.unwrap_or(&nowhere));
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
                "io.modelcontextprotocol/clientInfo": { "name": "scripted", "title": "Scripted client", "version": "1.0.0" },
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
        // No schemars integer format reaches a client: they are not JSON
        // Schema's, and Claude Code warned of each.
        let text = listed.to_string();
        assert!(
            !text.contains("\"format\":\"uint") && !text.contains("\"format\":\"int"),
            "{revision}: an integer format is listed"
        );
        assert!(text.contains("\"minimum\":0"), "{revision}: {text}");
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
                "review_request",
                "guidelines",
                "review_packet",
                "file_finding",
                "mark_nothing_found",
                "save_review",
                "outcome",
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
    // Nothing is asked on a file: no outcome to give.
    assert_eq!(
        client.refused("outcome", json!({ "request": "A1" })),
        ("AF-MCP-011".to_owned(), vec!["request".to_owned()])
    );
    // A selection and a review request are the application's (DL16), and
    // the refusal says so.
    assert_eq!(
        client.refused("review_request", json!({})),
        ("AF-MCP-017".to_owned(), Vec::new())
    );
    let said = client.send(
        "tools/call",
        json!({ "name": "review_request", "arguments": {} }),
    );
    assert!(
        said.to_string()
            .contains("Only the Assurance Forge application has a selection"),
        "{said}"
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
    // Named by the title it gives (STATELESS's client gives one).
    assert_eq!(
        written["findings"][0]["client"], "Scripted client",
        "{written}"
    );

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
    assert_eq!(
        review["findings"][0]["client"], "Scripted client",
        "{review}"
    );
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
    // LEGACY's client gives no title: it goes by its name.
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

// ===== The link to the open application (milestone 5, step 2, DL1 to DL4, DL11) =====

/// How an application in the tests answers: as the desktop does
/// (`Desktop::link_reply`), on a core with a sample open, counting calls,
/// and failing on purpose where a test asks it to.
struct Application {
    server: af_link::Server,
    calls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// Each call's client and title, as af-mcp sent them.
    clients: std::sync::Arc<std::sync::Mutex<Vec<Named>>>,
}

/// A call's client and title.
type Named = (Option<String>, Option<String>);

/// What an application does with a call the test says to fail: closes the
/// connection, as a crash would, unanswered.
#[derive(Clone)]
enum Fail {
    Never,
    /// Every `file_finding`.
    Filing,
    /// The first `review`, then never again.
    FirstReview,
    /// The first `review`, after writing this record of another
    /// application in that folder: the retry finds two.
    FirstReviewWithAnother(PathBuf, af_link::Record),
}

fn application(instances: &Path, sample: &str, fail: Fail) -> Application {
    use af_agent::{Call, Refusal, Request, Status, codes, modes};
    use std::sync::{Arc, Mutex};
    let path = format!(
        "{}/../../testdata/sacm/{sample}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
    assert!(matches!(
        core.open(&bytes),
        af_api::contract::OpenResult::Opened { .. }
    ));
    let core = Arc::new(Mutex::new(core));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let clients = Arc::new(Mutex::new(Vec::new()));
    let failed_review = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (counted, case) = (Arc::clone(&calls), sample.to_owned());
    let named = Arc::clone(&clients);
    let handler: af_link::Handler = Arc::new(move |instance: &str, call: af_link::Call| {
        if let Ok(mut calls) = counted.lock() {
            calls.push(call.tool.clone());
        }
        if let Ok(mut clients) = named.lock() {
            clients.push((call.client.clone(), call.title.clone()));
        }
        let fails = match &fail {
            Fail::Never => false,
            Fail::Filing => call.tool == "file_finding",
            Fail::FirstReview => {
                call.tool == "review"
                    && !failed_review.swap(true, std::sync::atomic::Ordering::SeqCst)
            }
            Fail::FirstReviewWithAnother(dir, record) => {
                let first = call.tool == "review"
                    && !failed_review.swap(true, std::sync::atomic::Ordering::SeqCst);
                if first {
                    let _ = std::fs::write(
                        dir.join("2.json"),
                        serde_json::to_vec(record).unwrap_or_default(),
                    );
                }
                first
            }
        };
        // A panic ends the connection's thread: af-mcp reads no reply.
        assert!(!fails, "failing on purpose");
        // af-mcp names its session, which a grant Once is for (DL6).
        assert!(
            call.session
                .as_deref()
                .is_some_and(|session| !session.is_empty())
        );
        let refused = |refusal: Refusal| af_link::Reply::Refused {
            code: refusal.code,
            arguments: refusal.arguments,
        };
        let context = af_api::AgentContext {
            answerer: instance,
            case: &case,
            client: call.client.as_deref(),
            at: call.at,
            mode: modes::APPLICATION,
        };
        let mut core = core
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let answered = match af_agent::call(&call.tool, call.arguments.as_ref()) {
            Err(refusal) => Err(refusal),
            Ok(Call::Status) => Ok(serde_json::to_value(Status {
                mode: modes::APPLICATION.to_owned(),
                case: None,
                case_open: true,
                sccg_version: String::new(),
                server_version: String::new(),
                allowed_folders: 0,
                applications: 1,
                waiting: false,
            })
            .unwrap_or_default()),
            Ok(Call::Cases | Call::OpenCase(_) | Call::SaveReview | Call::Outcome(_)) => {
                Err(Refusal::new(codes::APPLICATION_DECIDES, Vec::new()))
            }
            Ok(Call::Propose(asked)) => core
                .answer(Request::Propose(asked), context)
                .map(|answer| answer.to_value()),
            // As the desktop holds them: the user asked for G3, and G3 is
            // selected (DL16).
            Ok(Call::ReviewRequest(which)) => core
                .answer(
                    Request::ReviewRequest(
                        af_agent::InApplication {
                            asked: Some(af_agent::AskedReview {
                                id: "R1".to_owned(),
                                scope: "element".to_owned(),
                                nodes: vec!["G3".to_owned()],
                                at: 1_764_000_000_000,
                            }),
                            selected: Some("G3".to_owned()),
                        },
                        which,
                    ),
                    context,
                )
                .map(|answer| answer.to_value()),
            Ok(Call::Ask(request)) => core
                .answer(request, context)
                .map(|answer| answer.to_value()),
        };
        match answered {
            Ok(answer) => af_link::Reply::Answer { answer },
            Err(refusal) => refused(refusal),
        }
    });
    let server = af_link::Server::start(instances, "0.0.0-test", handler)
        .unwrap_or_else(|error| panic!("application: {error}"));
    Application {
        server,
        calls,
        clients,
    }
}

impl Application {
    fn calls(&self, tool: &str) -> usize {
        self.calls
            .lock()
            .map(|calls| calls.iter().filter(|each| *each == tool).count())
            .unwrap_or_default()
    }
}

fn instances(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("af-mcp-link-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn with_the_application_open_the_agent_works_on_its_case() {
    let dir = instances("open");
    let app = application(&dir, "prechecks.sacm.xmi", Fail::Never);
    let folder = scratch("open-with-application", &["prechecks.sacm.xmi"]);
    let mut client = Client::start_in(&[&folder], STATELESS, Some(&dir));
    // Found at the call: the application answers, and says so.
    let status = client.answered("status", json!({}));
    assert_eq!(status["mode"], "application", "{status}");
    // The client goes by its name, which grants are kept by, with its
    // title beside it for people.
    assert_eq!(
        app.clients
            .lock()
            .map(|clients| clients.clone())
            .unwrap_or_default(),
        vec![(
            Some("scripted".to_owned()),
            Some("Scripted client".to_owned())
        )]
    );
    assert_eq!(status["applications"], 1, "{status}");
    // af-mcp's own folders, still: status is af-mcp's on the link too.
    assert_eq!(status["allowed_folders"], 1, "{status}");
    let overview = client.answered("case_overview", json!({}));
    assert_eq!(overview["of"]["mode"], "application", "{overview}");
    assert_eq!(overview["of"]["case"], "prechecks.sacm.xmi");
    assert!(
        overview["of"]["state"]
            .as_str()
            .is_some_and(|state| state.starts_with(&app.server.record().instance)),
        "{overview}"
    );
    // The application decides what is open and when it is saved (DL11).
    for (tool, arguments) in [
        ("cases", json!({})),
        ("open_case", json!({ "path": "prechecks.sacm.xmi" })),
        ("save_review", json!({})),
    ] {
        assert_eq!(client.refused(tool, arguments).0, "AF-MCP-013", "{tool}");
    }
    // What the user asked to be reviewed, and the selection, are read
    // from the application (DL16), each node with its kind and profile.
    let asked = client.answered("review_request", json!({}));
    assert_eq!(asked["of"]["mode"], "application", "{asked}");
    assert_eq!(asked["request"]["id"], "R1", "{asked}");
    assert_eq!(asked["request"]["scope"], "element", "{asked}");
    assert_eq!(asked["request"]["nodes"][0]["id"], "G3", "{asked}");
    assert_eq!(asked["request"]["nodes"][0]["kind"], "goal", "{asked}");
    assert_eq!(
        asked["request"]["nodes"][0]["profile"], "claim_review",
        "{asked}"
    );
    assert_eq!(asked["selected"]["identifier"], "G3", "{asked}");
    // A proposal is the application's to take now: previewed there.
    let state = overview["of"]["state"].clone();
    let preview = client.answered(
        "propose",
        json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                           "text": "Brakes stop the car.", "language": "en" }],
            "state": state, "preview": true
        }),
    );
    assert_eq!(preview["changed"], json!(["G3"]), "{preview}");
    // Strictly read, still, and refused with the application's meaning.
    let (code, _) = client.refused("element", json!({ "id": "G3", "extra": 1 }));
    assert_eq!(code, "AF-MCP-011");
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_session_heals_as_the_application_comes_and_goes() {
    let dir = instances("heals");
    let folder = scratch("heals", &["prechecks.sacm.xmi"]);
    let mut client = Client::start_in(&[&folder], STATELESS, Some(&dir));
    // No application: the file mode of step 1.
    assert_eq!(client.answered("status", json!({}))["mode"], "none");
    let app = application(&dir, "prechecks.sacm.xmi", Fail::Never);
    assert_eq!(client.answered("status", json!({}))["mode"], "application");
    drop(app);
    // Gone: back on the file, its record removed or never answering.
    let status = client.answered("status", json!({}));
    assert_eq!(status["mode"], "none", "{status}");
    assert_eq!(status["applications"], 0);
    // And back again, a new instance: an answer of the old one is stale.
    let app = application(&dir, "prechecks.sacm.xmi", Fail::Never);
    assert_eq!(client.answered("status", json!({}))["mode"], "application");
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn several_applications_are_refused_and_counted() {
    let dir = instances("several");
    let first = application(&dir, "prechecks.sacm.xmi", Fail::Never);
    let other = instances("several-other");
    let second = application(&other, "prechecks.sacm.xmi", Fail::Never);
    // A second application's record, beside the first's.
    std::fs::write(
        dir.join("2.json"),
        serde_json::to_vec(second.server.record()).unwrap_or_default(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let mut client = Client::start_in(&[], STATELESS, Some(&dir));
    let status = client.answered("status", json!({}));
    assert_eq!(status["applications"], 2, "{status}");
    assert_eq!(
        client.refused("case_overview", json!({})),
        ("AF-MCP-007".to_owned(), vec!["2".to_owned()])
    );
    drop((first, second));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn a_read_is_tried_again_and_a_change_is_never_sent_twice() {
    let dir = instances("replay");
    // A change the link closes during: may or may not have been made, and
    // not sent again (AF-MCP-014).
    let app = application(&dir, "prechecks.sacm.xmi", Fail::Filing);
    let mut client = Client::start_in(&[], STATELESS, Some(&dir));
    let packet = client.answered("review_packet", json!({ "node": "G3" }));
    let pass = &packet["packet"]["passes"][0];
    let (code, _) = client.refused(
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guidelines": [pass["guideline_ids"][0]],
            "problem": "Vague."
        }),
    );
    assert_eq!(code, "AF-MCP-014");
    assert_eq!(app.calls("file_finding"), 1, "a change is sent once");
    drop(app);

    // A read the link closes during: tried once more, and answered.
    let app = application(&dir, "prechecks.sacm.xmi", Fail::FirstReview);
    let review = client.answered("review", json!({}));
    assert_eq!(review["of"]["mode"], "application", "{review}");
    assert_eq!(app.calls("review"), 2);
    drop(app);

    // A read tried again that finds several applications by then: refused,
    // never answered on a file instead (DL4).
    let other = instances("replay-other");
    let second = application(&other, "prechecks.sacm.xmi", Fail::Never);
    let app = application(
        &dir,
        "prechecks.sacm.xmi",
        Fail::FirstReviewWithAnother(dir.clone(), second.server.record().clone()),
    );
    assert_eq!(
        client.refused("review", json!({})),
        ("AF-MCP-007".to_owned(), vec!["2".to_owned()])
    );
    drop((app, second));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn a_review_not_saved_on_a_file_keeps_af_mcp_there_until_it_is() {
    let dir = instances("holding");
    let folder = scratch("holding", &["prechecks.sacm.xmi"]);
    let mut client = Client::start_in(&[&folder], STATELESS, Some(&dir));
    client.answered("open_case", json!({ "path": "prechecks.sacm.xmi" }));
    let packet = client.answered("review_packet", json!({ "node": "G3" }));
    let pass = &packet["packet"]["passes"][0];
    client.answered(
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guidelines": [pass["guideline_ids"][0]],
            "problem": "Vague."
        }),
    );
    // The application appears: the finding not saved keeps af-mcp on the
    // file, each answer saying the application waits (DL3).
    let app = application(&dir, "prechecks.sacm.xmi", Fail::Never);
    let review = client.answered("review", json!({}));
    assert_eq!(review["of"]["mode"], "file", "{review}");
    assert_eq!(review["of"]["waiting"], true, "{review}");
    let status = client.answered("status", json!({}));
    assert_eq!(status["waiting"], true, "{status}");
    assert_eq!(status["applications"], 1, "{status}");
    assert_eq!(app.calls("review"), 0);
    // Saved, the next call goes to the application.
    client.answered("save_review", json!({}));
    let review = client.answered("review", json!({}));
    assert_eq!(review["of"]["mode"], "application", "{review}");
    assert!(review["of"].get("waiting").is_none(), "{review}");
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&folder);
}
