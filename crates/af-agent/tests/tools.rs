//! The tool list is what agents may do (MF5): a test holds it, so a change
//! to it is seen. Every tool's arguments are a closed schema (MF9), and the
//! tools that only read are marked so (RA12).

use af_agent::{TOOLS, tool};

#[test]
fn the_tool_list_is_held() {
    let names: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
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
            "propose",
        ]
    );
}

#[test]
fn every_tool_takes_a_closed_object_and_answers_one() {
    for tool in TOOLS {
        let input = serde_json::to_value((tool.input)()).unwrap_or_default();
        assert_eq!(input["type"], "object", "{}", tool.name);
        assert_eq!(
            input["additionalProperties"], false,
            "{}: unknown arguments are refused",
            tool.name
        );
        let output = serde_json::to_value((tool.output)()).unwrap_or_default();
        assert_eq!(output["type"], "object", "{}", tool.name);
        assert!(!tool.description.is_empty(), "{}", tool.name);
    }
}

#[test]
fn the_read_tools_are_marked_read_only_and_the_rest_are_not() {
    let read_only: Vec<&str> = TOOLS
        .iter()
        .filter(|tool| tool.read_only)
        .map(|tool| tool.name)
        .collect();
    assert_eq!(
        read_only,
        [
            "status",
            "cases",
            "case_overview",
            "element",
            "argument_tree",
            "problems",
            "review",
            "guidelines",
            "review_packet"
        ]
    );
    assert!(tool("propose").is_some_and(|tool| !tool.read_only));
}

#[test]
fn limits_over_their_caps_are_refused_not_cut_down() {
    assert_eq!(af_agent::limit(None).ok(), Some(50));
    assert_eq!(af_agent::limit(Some(200)).ok(), Some(200));
    assert_eq!(
        af_agent::limit(Some(201)).err().map(|refusal| refusal.code),
        Some("AF-MCP-011".to_owned())
    );
    assert_eq!(
        af_agent::limit(Some(0)).err().map(|refusal| refusal.code),
        Some("AF-MCP-011".to_owned())
    );
    // A cursor is of the tool and the state it was made from.
    let cursor = af_agent::cursor("problems", "file.3", 50);
    assert_eq!(
        af_agent::read_cursor(Some(&cursor), "problems", "file.3").ok(),
        Some(50)
    );
    assert_eq!(
        af_agent::read_cursor(None, "problems", "file.3").ok(),
        Some(0)
    );
    for (tool, state) in [
        ("problems", "file.4"),
        ("argument_tree", "file.3"),
        ("problem", "file.3"),
    ] {
        assert_eq!(
            af_agent::read_cursor(Some(&cursor), tool, state)
                .err()
                .map(|refusal| refusal.code),
            Some("AF-MCP-012".to_owned()),
            "{tool} {state}"
        );
    }
}

fn refused_with(result: Result<af_agent::Call, af_agent::Refusal>) -> Vec<String> {
    match result {
        Ok(call) => panic!("read: {call:?}"),
        Err(refusal) => {
            assert_eq!(refusal.code, "AF-MCP-011");
            refusal.arguments
        }
    }
}

#[test]
fn a_call_is_read_strictly_naming_the_argument_wrong() {
    use af_agent::{Call, Request, TreeRequest, call};
    use serde_json::json;
    assert_eq!(call("status", None).ok(), Some(Call::Status));
    assert_eq!(
        call("argument_tree", Some(&json!({ "depth": 2 }))).ok(),
        Some(Call::Ask(Request::ArgumentTree(TreeRequest {
            depth: Some(2),
            ..TreeRequest::default()
        })))
    );
    // Every tool listed is one `call` reads: an unknown argument is named,
    // not the tool.
    for tool in af_agent::TOOLS {
        assert_eq!(
            refused_with(call(tool.name, Some(&json!({ "extra": 1 })))),
            ["extra"],
            "{}",
            tool.name
        );
    }
    assert_eq!(
        refused_with(call(
            "argument_tree",
            Some(&json!({ "from": "G1", "depth": "two" }))
        )),
        ["depth"]
    );
    assert_eq!(refused_with(call("element", Some(&json!({})))), ["id"]);
    assert_eq!(
        refused_with(call("file_finding", Some(&json!({ "problem": "x" })))),
        ["packet"]
    );
    assert_eq!(
        refused_with(call("status", Some(&json!([1])))),
        ["arguments"]
    );
    assert_eq!(refused_with(call("delete_case", None)), ["name"]);
}

#[test]
fn a_prompt_is_filled_with_its_arguments_only() {
    use std::collections::BTreeMap;
    let given = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    };
    let text = af_agent::prompt("review_node", &given(&[("node", "G3")]))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(text.contains("node G3 ") && !text.contains('{'), "{text}");
    assert!(af_agent::prompt("review_case", &given(&[])).is_ok());
    for (name, arguments, wrong) in [
        ("review_node", given(&[]), "node"),
        (
            "review_node",
            given(&[("node", "G3"), ("depth", "2")]),
            "depth",
        ),
        ("review_everything", given(&[]), "name"),
    ] {
        assert_eq!(
            af_agent::prompt(name, &arguments)
                .err()
                .map(|refusal| refusal.arguments),
            Some(vec![wrong.to_owned()])
        );
    }
}
