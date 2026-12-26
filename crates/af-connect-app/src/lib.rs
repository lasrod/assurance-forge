//! Assurance Forge Connect (#1621): one small window that connects the
//! user's AI tools to the af-mcp installed beside it, for a person who uses
//! Assurance Forge in the browser, whose page can change nothing on the
//! computer.
//!
//! It holds no case and reads none. The window is the list the desktop
//! application's Agents (MCP) dialog has (`ui/src/connect/`), and each
//! command answers with [`af_connect::shell`], as that application's do.
//! The page names a tool or a file, never a path or an address.
//!
//! `--smoke` starts it, writes on standard error whether it has its window
//! and finds af-mcp, and ends.

use af_connect::setup::{AgentFile, AgentServer, smoke_line};
use af_connect::{Done, Found, Tool, shell};
use tauri::Manager as _;

/// The web application, which this program is for.
const WEB_APPLICATION: &str = "https://app.assurance-forge.com/";

/// The Claude Desktop bundle of this version, for a tool that has an older
/// one: a package carries none, so the system's browser downloads the
/// release's (`ui/src/agents/agentSetup.ts`, `agentFile`). None where this
/// build is no release's, or the system has no Claude Desktop.
fn bundle(version: &str) -> Option<String> {
    let system = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows-x86_64",
        ("macos", "aarch64") => "macos-aarch64",
        _ => return None,
    };
    Some(format!(
        "https://github.com/lasrod/assurance-forge/releases/download/{version}/assurance-forge-{version}-{system}.mcpb"
    ))
}

fn here() -> Option<AgentServer> {
    shell::server(None).map(|server| AgentServer {
        bundle: (!tauri::is_dev())
            .then(|| bundle(env!("CARGO_PKG_VERSION")))
            .flatten(),
        ..server
    })
}

/// af-mcp beside this program, and whether its place lasts.
#[tauri::command]
fn agents_server() -> Option<AgentServer> {
    here()
}

#[tauri::command(async)]
fn agent_tools() -> Vec<Found> {
    shell::tools(here())
}

#[tauri::command(async)]
fn connect_agent_tool(tool: Tool, seen: Option<String>) -> Result<Done, af_connect::Refusal> {
    shell::connect(here(), tool, seen.as_deref())
}

#[tauri::command(async)]
fn disconnect_agent_tool(tool: Tool, seen: Option<String>) -> Result<Done, af_connect::Refusal> {
    shell::disconnect(here(), tool, seen.as_deref())
}

/// VS Code's or Cursor's install link, or the newer bundle.
#[tauri::command]
fn open_agent_file(which: AgentFile) -> Result<(), String> {
    shell::open(here().as_ref(), which).map_err(str::to_owned)
}

/// The web application, in the system's browser.
#[tauri::command]
fn open_web_application() -> Result<(), String> {
    shell::open_with_the_system(WEB_APPLICATION.to_owned()).map_err(str::to_owned)
}

#[tauri::command]
fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

/// Runs the program until its window closes; the exit code.
pub fn run(smoke: bool) -> i32 {
    let built = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            agents_server,
            agent_tools,
            connect_agent_tool,
            disconnect_agent_tool,
            open_agent_file,
            open_web_application,
            quit
        ])
        .setup(move |app| {
            af_window::main_window(app, "af-connect-app")?;
            if smoke {
                let window = app.get_webview_window("main").is_some();
                eprintln!("af-connect-app smoke window={window}");
                eprintln!("{}", smoke_line("af-connect-app", here().as_ref()));
                app.handle().exit(if window { 0 } else { 3 });
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    match built {
        Ok(app) => app.run_return(|_, _| {}),
        Err(error) => {
            eprintln!("af-connect-app failed error={error}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundle_is_the_file_the_release_workflow_names() {
        let expected = match std::env::consts::OS {
            "windows" => Some("windows-x86_64"),
            "macos" => Some("macos-aarch64"),
            _ => None,
        };
        assert_eq!(
            bundle("0.7.0"),
            expected.map(|system| format!(
                "https://github.com/lasrod/assurance-forge/releases/download/0.7.0/assurance-forge-0.7.0-{system}.mcpb"
            ))
        );
    }
}
