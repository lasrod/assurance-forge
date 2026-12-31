//! The bundle and the plugin launch af-mcp as their manifests say
//! (milestone 5, step 4; RA17): each laid out for this system as
//! `cargo xtask distribution` makes it, with this af-mcp in it, its command
//! and arguments read from its manifest with the client's variables put in,
//! as Claude Code and Claude Desktop do; af-mcp then answers `initialize`
//! and `tools/list`, with the tools the manifests list and the pass reviewer
//! names, and opens the cases of the folder the user chose. And what the
//! skill and the agent tell an agent to read is what af-mcp answers.

mod folder;

use std::collections::BTreeSet;
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use folder::Folder;
use serde_json::{Value, json};
use xtask::distribution::{self, Os};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn host() -> Os {
    Os::host().unwrap_or_else(|| panic!("no bundle for this system"))
}

/// `files` written under a scratch folder for `test`, af-mcp runnable.
fn lay_out(test: &str, files: &[distribution::File]) -> Folder {
    let folder = Folder::new(&format!("distribution-{test}"));
    for file in files {
        let path = folder.join(&file.path);
        std::fs::create_dir_all(path.parent().unwrap_or(&folder)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&path, &file.bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        #[cfg(unix)]
        if file.executable {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
    folder
}

/// A path as a client puts it into a variable: with `/`, as Claude Code
/// gives `${CLAUDE_PLUGIN_ROOT}` on Windows too.
fn slashed(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// `text` with each `${name}` of `given` put in; others are left as they
/// are, as both clients leave an option the user did not set.
fn put_in(text: &str, given: &[(&str, String)]) -> String {
    given.iter().fold(text.to_owned(), |text, (name, value)| {
        text.replace(&format!("${{{name}}}"), value)
    })
}

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Client {
    /// `command` with `args`, as the manifest gives them once filled in.
    fn launch(command: &str, args: &[String]) -> Self {
        Self::launch_in(command, args, &std::env::temp_dir())
    }

    /// The same, started in `folder`, as a client starts it in its own.
    fn launch_in(command: &str, args: &[String], folder: &Path) -> Self {
        let nowhere = std::env::temp_dir().join("af-mcp-tests-no-applications");
        let mut child = Command::new(command)
            .args(args)
            .current_dir(folder)
            .env(af_link::INSTANCES_VARIABLE, &nowhere)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|error| panic!("{command}: {error}"));
        let stdin = child.stdin.take().unwrap_or_else(|| panic!("stdin"));
        let stdout = BufReader::new(child.stdout.take().unwrap_or_else(|| panic!("stdout")));
        Self {
            child,
            stdin,
            stdout,
            next: 0,
        }
    }

    fn write(&mut self, message: &Value) {
        let line = format!("{message}\n");
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
            .unwrap_or_else(|error| panic!("write: {error}"));
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            let read = self
                .stdout
                .read_line(&mut line)
                .unwrap_or_else(|e| panic!("read: {e}"));
            assert!(read > 0, "af-mcp closed its output");
            let message: Value =
                serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line}"));
            if message["id"] == id {
                return message;
            }
        }
    }

    /// The handshake a 2025-11-25 client makes, as Claude Code and Claude
    /// Desktop do; what af-mcp answers.
    fn initialize(&mut self) -> Value {
        let answer = self.send(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "distribution-check", "version": "1.0.0" }
            }),
        );
        self.write(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        answer
    }

    fn tools(&mut self) -> Vec<String> {
        let listed = self.send("tools/list", json!({}));
        listed["result"]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("{listed}"))
            .iter()
            .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
            .collect()
    }

    /// A tool's structured answer; a refusal fails the test.
    fn call(&mut self, name: &str, arguments: Value) -> Value {
        let answer = self.send(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        assert_ne!(answer["result"]["isError"], true, "{name}: {answer}");
        answer["result"]["structuredContent"].clone()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn af_mcp() -> Vec<u8> {
    std::fs::read(env!("CARGO_BIN_EXE_af-mcp")).unwrap_or_else(|e| panic!("af-mcp: {e}"))
}

fn server(binary: &[u8]) -> distribution::Server<'_> {
    distribution::Server {
        binary,
        licences: "The licences",
    }
}

fn version() -> String {
    distribution::version(&root()).unwrap_or_else(|e| panic!("{e}"))
}

/// af-mcp's tools, as it lists them.
fn listed() -> Vec<String> {
    af_mcp::tools()
        .iter()
        .map(|tool| tool.name.to_string())
        .collect()
}

/// The sample cases' folder, as a user would choose it.
fn samples() -> String {
    slashed(
        &root()
            .join("testdata/sacm")
            .canonicalize()
            .unwrap_or_else(|e| panic!("{e}")),
    )
}

/// The server's command and arguments as `.mcp.json` gives them, filled in.
fn plugin_launch(folder: &Path, chosen: Option<&str>) -> (String, Vec<String>) {
    let config: Value = serde_json::from_slice(
        &std::fs::read(folder.join(".mcp.json")).unwrap_or_else(|e| panic!("{e}")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let server = &config["mcpServers"][distribution::NAME];
    let mut given = vec![("CLAUDE_PLUGIN_ROOT", slashed(folder))];
    if let Some(chosen) = chosen {
        given.push(("user_config.allowed_folder", chosen.to_owned()));
    }
    let command = put_in(server["command"].as_str().unwrap_or_default(), &given);
    let args = server["args"]
        .as_array()
        .unwrap_or_else(|| panic!("{server}"))
        .iter()
        .map(|arg| put_in(arg.as_str().unwrap_or_default(), &given))
        .collect();
    (command, args)
}

#[test]
fn the_plugins_mcp_json_launches_af_mcp_which_answers_initialize_and_tools_list() {
    let files = distribution::plugin(&root(), host(), &version(), &server(&af_mcp()))
        .unwrap_or_else(|e| panic!("{e}"));
    let folder = lay_out("plugin", &files);
    let (command, args) = plugin_launch(&folder, Some(&samples()));
    let mut client = Client::launch(&command, &args);
    let initialized = client.initialize();
    assert_eq!(
        initialized["result"]["serverInfo"]["name"], "af-mcp",
        "{initialized}"
    );
    assert_eq!(
        initialized["result"]["serverInfo"]["version"],
        json!(version())
    );
    assert_eq!(client.tools(), listed());
    // The folder the user chose is the one allowed.
    let cases = client.call("cases", json!({}));
    let paths = cases.to_string();
    assert!(
        paths.contains("sacm_example_core_argument.sacm.xmi"),
        "{cases}"
    );

    // Left unset, the option reaches af-mcp empty, as Claude Code puts it in
    // (`claude mcp list` shows `--allow ` and the server connected), or as
    // the placeholder itself, as a client that leaves it might: neither is
    // a folder. af-mcp starts, lists its tools, and opens nothing, not even
    // the folder it was started in, here one full of cases.
    let started_in = root().join("testdata/sacm");
    for (unset, expected) in [(Some(""), ""), (None, "${user_config.allowed_folder}")] {
        let (command, args) = plugin_launch(&folder, unset);
        assert_eq!(args, ["--allow", expected]);
        let mut client = Client::launch_in(&command, &args, &started_in);
        client.initialize();
        assert_eq!(client.tools(), listed());
        let status = client.call("status", json!({}));
        assert_eq!(status["allowed_folders"], 0, "{status}");
        let answer = client.send("tools/call", json!({ "name": "cases", "arguments": {} }));
        assert!(answer.to_string().contains("AF-MCP-002"), "{answer}");
    }
}

#[test]
fn the_bundles_manifest_launches_af_mcp_which_answers_initialize_and_tools_list() {
    let files = distribution::bundle(&root(), host(), &version(), &server(&af_mcp()))
        .unwrap_or_else(|e| panic!("{e}"));
    let folder = lay_out("bundle", &files);
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(folder.join("manifest.json")).unwrap_or_else(|e| panic!("{e}")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let config = &manifest["server"]["mcp_config"];
    assert!(
        config.get("platform_overrides").is_none(),
        "one bundle per system"
    );
    let given = [
        ("__dirname", slashed(&folder)),
        ("user_config.allowed_folder", samples()),
    ];
    let command = put_in(config["command"].as_str().unwrap_or_default(), &given);
    let args: Vec<String> = config["args"]
        .as_array()
        .unwrap_or_else(|| panic!("{config}"))
        .iter()
        .map(|arg| put_in(arg.as_str().unwrap_or_default(), &given))
        .collect();
    let mut client = Client::launch(&command, &args);
    let initialized = client.initialize();
    assert_eq!(
        initialized["result"]["serverInfo"]["name"], "af-mcp",
        "{initialized}"
    );
    let tools = client.tools();
    assert_eq!(tools, listed());
    // The tools the manifest shows are af-mcp's.
    let shown: Vec<String> = manifest["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{manifest}"))
        .iter()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        shown.iter().collect::<BTreeSet<_>>(),
        tools.iter().collect::<BTreeSet<_>>()
    );
    assert!(
        client
            .call("cases", json!({}))
            .to_string()
            .contains("sacm_example_core_argument.sacm.xmi")
    );
}

/// What the challenger may call (G2 of the challenge round): what the pass
/// reviewer may, by both names, and nothing that changes the case or reads
/// what the session filed: no `propose`, `review` or `save_review`.
#[test]
fn the_challenger_may_call_only_what_the_pass_reviewer_may() {
    let read = |agent: &str| {
        let text = std::fs::read_to_string(
            root()
                .join(distribution::PLUGIN)
                .join(format!("agents/{agent}.md")),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let (keys, _) = distribution::frontmatter(&text.replace("\r\n", "\n"))
            .unwrap_or_else(|error| panic!("{error}"));
        distribution::agent_tools(&keys["tools"], distribution::NAME)
            .unwrap_or_else(|tool| panic!("{tool}"))
            .into_iter()
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(read("challenger"), read("pass-reviewer"));
}

/// Every agent of the plugin names only tools af-mcp has.
#[test]
fn each_agent_of_the_plugin_names_only_af_mcps_tools() {
    let folder = root().join(distribution::PLUGIN).join("agents");
    let listed = listed();
    let mut agents = 0;
    for entry in std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{e}"));
        let text = text.replace("\r\n", "\n");
        let (keys, _) = distribution::frontmatter(&text).unwrap_or_else(|error| panic!("{error}"));
        let tools = distribution::agent_tools(&keys["tools"], distribution::NAME)
            .unwrap_or_else(|tool| panic!("{tool}"));
        for (server, tool) in tools {
            assert_eq!(server, distribution::NAME, "{}", path.display());
            assert!(listed.contains(&tool), "{}: {tool}", path.display());
        }
        agents += 1;
    }
    assert!(agents > 0);
}

/// #1860: the coordinator handles repairs after the isolated passes.
#[test]
fn the_review_skill_proposes_supported_repairs_after_the_passes() {
    let path = root()
        .join(distribution::PLUGIN)
        .join("skills/review/SKILL.md");
    let skill = std::fs::read_to_string(path).expect("review skill");
    let words = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for rule in [
        "Apply `review_pass_merge` to their reports before you propose",
        "propose nothing for the node",
        "only this node's current, open findings",
        "call `propose` with `answers` set to its finding id",
        "`after` with the preceding proposal id",
        "name any missing fact, evidence or decision",
        "proposals need the application",
        "findings only, skip proposals",
        "Never propose a change for a challenge",
    ] {
        assert!(words.contains(rule), "missing review rule: {rule}");
    }
}

/// One node or many, a review judges evidence, and does with a finding of
/// another role, by the same words, which the server's prompts give too
/// (#1924, #1931).
#[test]
fn both_ways_of_reviewing_say_the_same_of_evidence_and_of_another_role() {
    for path in [
        "skills/review/SKILL.md",
        "agents/pass-reviewer.md",
        "agents/batch-reviewer.md",
    ] {
        let text = std::fs::read_to_string(root().join(distribution::PLUGIN).join(path))
            .unwrap_or_else(|e| panic!("{e}"))
            .replace('`', "");
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(af_agent::REVIEW_EVIDENCE), "{path}");
        assert!(words.contains(af_agent::REVIEW_ANOTHER_ROLE), "{path}");
    }
    for name in ["review_node", "review_case"] {
        let prompt = (af_agent::PROMPTS.iter())
            .find(|prompt| prompt.name == name)
            .unwrap_or_else(|| panic!("{name}"));
        assert!(prompt.text.contains(af_agent::REVIEW_EVIDENCE), "{name}");
        assert!(
            prompt.text.contains(af_agent::REVIEW_ANOTHER_ROLE),
            "{name}"
        );
    }
}

/// Wherever a reviewer is told not to file an open problem again, the
/// exception is said with it: the rule on a finding of another role files
/// one again (#1931).
#[test]
fn no_word_against_filing_again_leaves_out_another_role() {
    let mut texts: Vec<(String, String)> = [
        "skills/review/SKILL.md",
        "agents/pass-reviewer.md",
        "agents/batch-reviewer.md",
    ]
    .into_iter()
    .map(|path| {
        let text = std::fs::read_to_string(root().join(distribution::PLUGIN).join(path))
            .unwrap_or_else(|e| panic!("{e}"));
        (path.to_owned(), text)
    })
    .collect();
    for prompt in af_agent::PROMPTS {
        if ["review_node", "review_case"].contains(&prompt.name) {
            texts.push((prompt.name.to_owned(), prompt.text.to_owned()));
        }
    }
    for tool in af_agent::TOOLS {
        if ["record_reviews", "cite_finding"].contains(&tool.name) {
            texts.push((tool.name.to_owned(), tool.description.to_owned()));
        }
    }
    let instructions = af_agent::INSTRUCTIONS.to_owned();
    texts.push(("the instructions".to_owned(), instructions));
    assert_eq!(texts.len(), 8, "setup");
    for (name, text) in texts {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut said = 0;
        for against in [
            "not filed again",
            "not file again",
            "instead of filed again",
            "instead of filing the same problem again",
            "not file that problem again",
        ] {
            for (at, _) in words.match_indices(against) {
                let after = &words[at + against.len()..];
                assert!(
                    after.starts_with(", unless") || after.starts_with(" unless"),
                    "{name}: {against}"
                );
                let clause = after.split([';', '.', ':']).next().unwrap_or_default();
                assert!(clause.contains("of another role"), "{name}: {clause}");
                said += 1;
            }
        }
        assert!(said > 0, "{name} says it in words this does not know");
    }
}

/// A challenge that could not read the evidence is not finished, however it
/// is asked for: no mark says that nothing was found (CR6).
#[test]
fn a_challenge_with_evidence_not_read_marks_nothing() {
    let skill = root()
        .join(distribution::PLUGIN)
        .join("skills/challenge/SKILL.md");
    let skill = std::fs::read_to_string(skill).unwrap_or_else(|e| panic!("{e}"));
    let prompt = (af_agent::PROMPTS.iter())
        .find(|prompt| prompt.name == "challenge_node")
        .unwrap_or_else(|| panic!("challenge_node"));
    for text in [skill.as_str(), prompt.text] {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains("do not mark the node"), "{words}");
        assert!(words.contains("not finished"), "{words}");
        assert!(words.contains("read all the evidence the node rests on"));
    }
}

/// What the pass reviewer may call: af-mcp's tools, and of them only those
/// a reviewer of one pass needs (no `propose`, no `save_review`, no
/// `open_case`; no `review`, `problems`, `case_overview` or `find`, which give what
/// the other passes of its review filed, MF17; `cited_file`, for what a
/// Solution's or Context's file shows, #1025), by the plugin's server and
/// by the name the MCP dialog registers it under.
#[test]
fn the_pass_reviewer_may_call_only_af_mcps_reading_and_filing_tools() {
    may_call_only(
        "pass-reviewer",
        &[
            "status",
            "element",
            "cited_file",
            "argument_tree",
            "guidelines",
            "review_packet",
            "file_finding",
            "mark_nothing_found",
            "assess",
            "cite_finding",
            "no_longer_applies",
            "amend_finding",
            "withdraw_finding",
            "outcome",
        ],
    );
}

/// What the batch reviewer may call (#1924): what the pass reviewer may, by
/// the tools for many nodes, and likewise nothing that changes the case,
/// saves, opens another, or gives what others filed.
#[test]
fn the_batch_reviewer_may_call_only_af_mcps_reading_and_filing_tools() {
    may_call_only(
        "batch-reviewer",
        &[
            "element",
            "cited_file",
            "guidelines",
            "review_packets",
            "record_reviews",
            "review_packet",
            "file_finding",
            "cite_finding",
            "no_longer_applies",
            "amend_finding",
            "withdraw_finding",
            "outcome",
        ],
    );
}

fn may_call_only(agent: &str, reviewing: &[&str]) {
    let text = std::fs::read_to_string(
        root()
            .join(distribution::PLUGIN)
            .join(format!("agents/{agent}.md")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let (keys, _) = distribution::frontmatter(&text.replace("\r\n", "\n"))
        .unwrap_or_else(|error| panic!("{error}"));
    let tools = distribution::agent_tools(&keys["tools"], distribution::NAME)
        .unwrap_or_else(|tool| panic!("{tool}"));
    let listed = listed();
    let reviewing: BTreeSet<&str> = reviewing.iter().copied().collect();
    for (server, tool) in &tools {
        assert_eq!(server, distribution::NAME);
        assert!(listed.contains(tool), "{tool} is not af-mcp's");
    }
    let names: BTreeSet<&str> = tools.iter().map(|(_, tool)| tool.as_str()).collect();
    assert_eq!(names, reviewing);
    // Each under both names.
    assert_eq!(tools.len(), 2 * reviewing.len());
}

/// What af-mcp answers to `review_packet` of a goal with an open finding
/// filed when it was a Solution: its report says so, and so does each tool.
fn packet_with_a_finding_of_another_role() -> Value {
    use af_api::contract::{OpenResult, ReviewResult, ReviewWrite};
    let case = "prechecks.sacm.xmi";
    let bytes = std::fs::read(Path::new(&samples()).join(case)).unwrap_or_else(|e| panic!("{e}"));
    let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let filed = core.file_finding("G3", &["LF.5".to_owned()], "Dry roads.", None, None, 1.0);
    assert!(matches!(filed, ReviewResult::Done { .. }), "{filed:?}");
    let ReviewWrite::Written { json, .. } = core.write_review(case, 2.0) else {
        panic!("setup: not written");
    };
    let mut report: Value = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    report["findings"][0]["filedAgainst"]["role"] = "evidence".into();
    report["findings"][0]["pass"] = Value::Null;
    let beside = af_review::report::name_beside(case, "json");
    let file = |path: &str, bytes: Vec<u8>| distribution::File {
        path: path.to_owned(),
        bytes,
        executable: false,
    };
    let folder = lay_out(
        "another-role",
        &[
            file(case, bytes),
            file(&beside, report.to_string().into_bytes()),
        ],
    );
    let mut client = Client::launch(
        env!("CARGO_BIN_EXE_af-mcp"),
        &["--allow".to_owned(), slashed(&folder)],
    );
    client.initialize();
    let path = slashed(&folder.join(case));
    client.call("open_case", json!({ "path": path }));
    let one = client.call("review_packet", json!({ "node": "G3" }));
    let many = client.call("review_packets", json!({ "nodes": ["G3"] }));
    for packages in [
        &one["packet"]["data_packages"],
        &many["nodes"][0]["data_packages"],
    ] {
        let history = (packages.as_array().into_iter().flatten())
            .find(|package| package["id"] == "CHANGE_HISTORY");
        let history = history.unwrap_or_else(|| panic!("{packages}"));
        let prior = &history["data"]["prior_findings"][0];
        assert_eq!(prior["element_type"], "GSN Solution", "{prior}");
    }
    one
}

/// Each name the skill and the agent put in code (`like_this`) is a tool of
/// af-mcp, a field of what it answers on the sample, a value they say it
/// gives, or the agent's own name: a renamed field fails here rather than
/// mislead an agent.
#[test]
fn what_the_skill_and_the_agent_name_is_what_af_mcp_answers() {
    let mut client = Client::launch(
        env!("CARGO_BIN_EXE_af-mcp"),
        &["--allow".to_owned(), samples()],
    );
    client.initialize();
    let path = format!("{}/sacm_example_core_argument.sacm.xmi", samples());
    let mut answers = vec![
        client.call("status", json!({})),
        client.call("open_case", json!({ "path": path })),
    ];
    let tree = client.call("argument_tree", json!({ "limit": 1 }));
    let node = tree.to_string();
    answers.push(tree.clone());
    let first = tree["rows"][0]["node"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{node}"))
        .to_owned();
    let packet = client.call("review_packet", json!({ "node": first }));
    answers.push(packet.clone());
    answers.push(client.call("element", json!({ "id": first })));
    // The request a tool takes is a field too, and what it answers: a field
    // an answer gives only for a challenge, such as `counter_goal_gone`.
    let schemas: Vec<Value> = af_mcp::tools()
        .iter()
        .flat_map(|tool| {
            std::iter::once(Value::Object((*tool.input_schema).clone())).chain(
                tool.output_schema
                    .as_ref()
                    .map(|schema| Value::Object((**schema).clone())),
            )
        })
        .collect();
    answers.extend(schemas);
    answers.push(packet_with_a_finding_of_another_role());

    let mut fields = BTreeSet::new();
    fn walk(value: &Value, fields: &mut BTreeSet<String>) {
        match value {
            Value::Object(object) => {
                for (key, inner) in object {
                    fields.insert(key.clone());
                    walk(inner, fields);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, fields)),
            _ => {}
        }
    }
    answers.iter().for_each(|answer| walk(answer, &mut fields));
    let tools = listed();
    // The assessment codes the packet's `review_result` sends (G5 of the
    // SCCG 0.12 plan), which the skill and the agents name: values, not
    // fields, taken from the packet af-mcp answered.
    fn codes(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(object) => {
                for (key, inner) in object {
                    if key == "assessment_codes" {
                        found.extend(
                            inner
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|code| code["id"].as_str())
                                .map(str::to_owned),
                        );
                    }
                    codes(inner, found);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| codes(item, found)),
            _ => {}
        }
    }
    let mut assessment_codes = Vec::new();
    codes(&packet, &mut assessment_codes);
    assert_eq!(
        assessment_codes,
        ["finding", "no_finding", "not_applicable", "cannot_judge"],
        "{packet}"
    );
    // Values `outcome` and `status` give (`saved_by`'s too, #1045), and the
    // agent's own name.
    let values = [
        "not_performed",
        "allowed",
        "refused",
        "file",
        af_agent::saves::DOWNLOAD,
        "assurance-forge:pass-reviewer",
        "assurance-forge:batch-reviewer",
        "assurance-forge:challenger",
        "challenge",
        // In a packet's element, where the agent itself filed on a node that
        // has another role since: a person changes it, so not on a file
        // (`af-review`'s `issue_2006_a_packet_says_which_findings_are_of_another_role`).
        "findings_of_another_role",
    ];

    for path in [
        "skills/build/SKILL.md",
        "skills/review/SKILL.md",
        "agents/pass-reviewer.md",
        "agents/batch-reviewer.md",
        "skills/challenge/SKILL.md",
        "agents/challenger.md",
    ] {
        let text = std::fs::read_to_string(root().join(distribution::PLUGIN).join(path))
            .unwrap_or_else(|e| panic!("{e}"));
        let body = text.split("\n---").nth(1).unwrap_or_default();
        for (index, piece) in body.split('`').enumerate() {
            if index % 2 == 0 {
                continue;
            }
            let known = tools.iter().any(|tool| tool == piece)
                || fields.contains(piece)
                || values.contains(&piece)
                || assessment_codes.iter().any(|code| code == piece);
            assert!(
                known,
                "{path}: `{piece}` is not a tool, a field or a value of af-mcp's"
            );
        }
    }
}
