//! The user's own agents over MCP, and the addresses opened in the browser.

use crate::agent_setup::{self, AgentFile, AgentServer, agent_server};
use crate::{Shared, address, link, lock};
use std::path::PathBuf;
use tauri::Manager;

/// af-mcp beside this application, and the bundle and the plugin its
/// package carries (milestone 5, step 4; DI8, DI10, DI11).
#[tauri::command]
pub(crate) fn agents_server(app: tauri::AppHandle) -> Option<AgentServer> {
    this_agent_server(&app)
}

pub(crate) fn this_agent_server(app: &tauri::AppHandle) -> Option<AgentServer> {
    let exe = std::env::current_exe().ok()?;
    let resources = app.path().resource_dir().ok();
    // The AppImage runtime's: the file and its mount (DI10).
    let file = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let mount = std::env::var_os("APPDIR").map(PathBuf::from);
    let appimage = file.as_deref().zip(mount.as_deref());
    agent_server(&exe, resources.as_deref(), appimage)
}

/// Opens the bundle with the program the system has for it (Claude
/// Desktop installs it from there, asking first), the plugin's folder in
/// the file manager (DI11), or VS Code's or Cursor's link that installs
/// af-mcp, built here from af-mcp's path, which the client opens and asks
/// about (#1321). The page names which, never a path or a link.
///
/// On a thread of its own: a file no program is set for has Windows ask
/// the user which, and ShellExecute waits for that answer, which must hold
/// neither the window nor the page's commands. The answer waits a moment
/// for it: Windows' ShellExecute and macOS's `open` say whether a program
/// took the file; on Linux `xdg-open` may run the program in the
/// foreground, so it is started and not waited for. Still asking after
/// that moment is taken as opened: the system is asking the user.
#[tauri::command]
pub(crate) fn open_agent_file(app: tauri::AppHandle, which: AgentFile) -> Result<(), String> {
    let server = this_agent_server(&app).ok_or("agent-file-missing")?;
    let path = agent_setup::agent_file(&server, which)?;
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("open-agent-file".to_owned())
        .spawn(move || {
            let opened = if cfg!(target_os = "macos") {
                open::that(&path)
            } else {
                open::that_detached(&path)
            };
            let _ = answer.send(opened.is_ok());
        })
        .map_err(|_| "agent-file-unopened".to_owned())?;
    match answered.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(true) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Ok(false) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err("agent-file-unopened".to_owned())
        }
    }
}

/// One look or change at a time: each reads a tool's settings whole.
static TOOLS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The user's folders and this application's af-mcp, for `act`; refused
/// where af-mcp is not there or its place does not last (DI10): a tool
/// would keep a path that goes.
fn with_tools<T>(
    app: &tauri::AppHandle,
    act: impl FnOnce(&af_connect::Places, &std::path::Path) -> T,
) -> Option<T> {
    let server = this_agent_server(app).filter(|at| at.found && at.temporary.is_none())?;
    let places = af_connect::Places::of_this_user()?;
    // Nothing is kept behind the lock, so one a panic left is as good.
    let _one = TOOLS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // A path that is not text was given another here: not af-mcp's.
    let af_mcp = std::path::Path::new(&server.path);
    af_mcp.is_file().then(|| act(&places, af_mcp))
}

/// How each AI tool on this computer that can be connected is set up
/// (#1619, DI16); none where this application's af-mcp cannot be given.
/// Claude Desktop has no Linux version.
#[tauri::command(async)]
pub(crate) fn agent_tools(app: tauri::AppHandle) -> Vec<af_connect::Found> {
    with_tools(&app, |places, af_mcp| {
        af_connect::TOOLS
            .into_iter()
            .filter(|tool| !(cfg!(target_os = "linux") && *tool == af_connect::Tool::ClaudeDesktop))
            .map(|tool| af_connect::look(tool, places, af_mcp))
            .collect()
    })
    .unwrap_or_default()
}

/// Has `tool` start this application's af-mcp, as the user confirmed
/// (#1619, DI16). `seen` is the word the shell gave for the entry they were
/// shown, only compared with that of the one there now. The page names the tool alone; the shell finds its settings and
/// af-mcp itself.
#[tauri::command(async)]
pub(crate) fn connect_agent_tool(
    app: tauri::AppHandle,
    tool: af_connect::Tool,
    seen: Option<String>,
) -> Result<af_connect::Done, String> {
    with_tools(&app, |places, af_mcp| {
        af_connect::connect(tool, places, af_mcp, seen.as_deref())
    })
    .unwrap_or(Err(af_connect::Refused::Nothing))
    .map_err(|refused| refused.code().to_owned())
}

/// Takes this application's af-mcp out of `tool` (#1619, DI16).
#[tauri::command(async)]
pub(crate) fn disconnect_agent_tool(
    app: tauri::AppHandle,
    tool: af_connect::Tool,
    seen: Option<String>,
) -> Result<af_connect::Done, String> {
    with_tools(&app, |places, af_mcp| {
        af_connect::disconnect(tool, places, af_mcp, seen.as_deref())
    })
    .unwrap_or(Err(af_connect::Refused::Nothing))
    .map_err(|refused| refused.code().to_owned())
}

/// Opens a web address in the system's browser (#1038, CS9): only an
/// `http` or `https` address, as the parser writes it, that the open case
/// holds ([`address::checked`]). Never a path or a file.
#[tauri::command]
pub(crate) fn open_address(state: Shared<'_>, address: String) -> Result<(), String> {
    let href = address::checked(&lock(&state)?.core, &address)?;
    address::open(href).map_err(str::to_owned)
}

/// Opens one of the product's own addresses in the system's browser
/// (#1081, CS12): only one on the fixed list the shell holds
/// ([`address::product`]), such as the SCCG catalogue's licence. Never a
/// path, and never an address of the page's choosing.
#[tauri::command]
pub(crate) fn open_product_address(address: String) -> Result<(), String> {
    let href = address::checked_product(&address)?;
    address::open(href).map_err(str::to_owned)
}

/// The agents: the setting, the questions waiting, the clients and their
/// latest requests (milestone 5, step 2, DL5, DL10).
#[tauri::command]
pub(crate) fn agents(state: Shared<'_>) -> Result<af_api::contract::Agents, String> {
    Ok(lock(&state)?.agents())
}

/// Agents (MCP) on or off (DL5), with the clients always allowed to file,
/// as the page keeps them per user. On, the link listens.
#[tauri::command]
pub(crate) fn set_agents(
    app: tauri::AppHandle,
    state: Shared<'_>,
    on: bool,
    always: Vec<String>,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        let handler = link::handler(app.clone());
        // Each connection's end is a security event (SD13).
        let events = desktop.security_log().link_events();
        desktop.set_agents(on, always, || {
            let dir = af_link::instances()
                .ok_or_else(|| std::io::Error::other("no folder for instance records"))?;
            af_link::Server::start_with(
                &dir,
                env!("CARGO_PKG_VERSION"),
                handler,
                af_link::Limits::default(),
                Some(events),
            )
        });
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user's active review request and the node selected now (DL16), as
/// the page holds them: what an agent's `review_request` reads.
#[tauri::command]
pub(crate) fn tell_agents(
    state: Shared<'_>,
    asked: Option<af_api::contract::ReviewAsk>,
    selected: Option<String>,
) -> Result<(), String> {
    lock(&state)?.tell_agents(asked.as_ref(), selected);
    Ok(())
}

/// The patterns of the library the page shows, with their texts (TP15,
/// #900): what an agent reads over the link. The page names no folder and
/// no path; nothing is read or written here.
#[tauri::command]
pub(crate) fn tell_agents_patterns(
    state: Shared<'_>,
    patterns: Vec<af_api::contract::LibraryPattern>,
) -> Result<(), String> {
    lock(&state)?.tell_agents_patterns(patterns);
    Ok(())
}

/// The user's answer to the question `id` (DL6, DL7), with `library`
/// whether they included their pattern library (TP15, #900).
#[tauri::command]
pub(crate) fn answer_agent(
    app: tauri::AppHandle,
    state: Shared<'_>,
    id: String,
    answer: af_agent::grants::Answer,
    library: bool,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop
            .answer_ask(&id, answer, library)
            .map_err(|refusal| refusal.code)?;
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// When an agent may challenge (CR11 of the challenge round): `whenAsked`,
/// `whileBuilding` or `never`, as the page keeps it per user beside the
/// Agents (MCP) setting (DL14). Refused with `core-serialize` for another
/// word, and nothing changes.
#[tauri::command]
pub(crate) fn set_agent_challenges(state: Shared<'_>, setting: String) -> Result<(), String> {
    let setting = af_agent::ChallengeSetting::from_word(&setting)
        .ok_or_else(|| "core-serialize".to_owned())?;
    lock(&state)?.set_agent_challenges(setting);
    Ok(())
}

/// How many findings an agent files on the case before the user
/// is asked whether it may file more (ASVS V2.4.1, #1151), as the page keeps
/// it beside the Agents (MCP) setting: kept within 1 to 500.
///
/// A question waiting below a raised cap is answered by it: logged, the
/// page told, and the agents as they are now given back.
#[tauri::command]
pub(crate) fn set_agent_findings_cap(
    app: tauri::AppHandle,
    state: Shared<'_>,
    cap: u32,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.set_agent_findings_cap(cap);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user stopped sharing their pattern library with `client` (TP15,
/// #900): reading the case stays.
#[tauri::command]
pub(crate) fn withdraw_agent_library(
    app: tauri::AppHandle,
    state: Shared<'_>,
    client: String,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.withdraw_agent_library(&client);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}

/// The user withdrew **Always for this client** from `client` (#1280): it
/// is asked at its next filing, whether Agents (MCP) is on or off.
#[tauri::command]
pub(crate) fn withdraw_agent_always(
    app: tauri::AppHandle,
    state: Shared<'_>,
    client: String,
) -> Result<af_api::contract::Agents, String> {
    let (agents, events) = {
        let mut desktop = lock(&state)?;
        desktop.withdraw_agent_always(&client);
        (desktop.agents(), desktop.take_agent_events())
    };
    link::emit(&app, events);
    Ok(agents)
}
