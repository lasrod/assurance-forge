//! af-mcp: launched by the user's agent, with the folders the user allows
//! it (`--allow <folder>`, once or more). It speaks MCP on stdin and
//! stdout; its log is on stderr, a line of JSON for each event
//! (`af_mcp::log`).

fn main() -> std::process::ExitCode {
    af_mcp::run::run(af_mcp::Build::default())
}
