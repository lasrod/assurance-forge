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
