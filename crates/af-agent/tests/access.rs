//! What each tool needs and where it is answered (`af_agent::access`) is
//! recorded for every tool, once, in the tool list's order, and names only
//! codes an agent is told the meaning of. af-api's and af-mcp's
//! `tests/access.rs` hold it to what they do.

use std::collections::BTreeSet;

use af_agent::access::{ACCESS, OF_A_BUILD, TO_THE_PAGE};
use af_agent::{TOOLS, meaning};

#[test]
fn every_tool_is_recorded_once_in_the_lists_order() {
    let tools: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
    let recorded: Vec<&str> = ACCESS.iter().map(|access| access.tool).collect();
    assert_eq!(recorded, tools);
}

#[test]
fn every_code_a_tool_is_refused_with_has_a_meaning() {
    for access in ACCESS {
        for code in access.refusals() {
            assert!(meaning(code).is_some(), "{}: {code}", access.tool);
        }
    }
}

#[test]
fn every_af_mcp_code_is_a_tools_refusal_or_said_to_the_page() {
    let refused: BTreeSet<&str> = ACCESS
        .iter()
        .flat_map(|access| access.refusals())
        .chain(TO_THE_PAGE.iter().chain(OF_A_BUILD).copied())
        .collect();
    let missing: Vec<&str> = af_agent::meanings::MEANINGS
        .iter()
        .map(|(code, _)| *code)
        .filter(|code| code.starts_with("AF-MCP-") && !refused.contains(code))
        .collect();
    assert!(missing.is_empty(), "no tool is refused with {missing:?}");
    for code in TO_THE_PAGE.iter().chain(OF_A_BUILD) {
        assert!(meaning(code).is_some(), "{code}");
        assert!(
            ACCESS
                .iter()
                .all(|access| !access.refusals().contains(code)),
            "{code}"
        );
    }
}
