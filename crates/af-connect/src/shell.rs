//! What a desktop program does for its page: finds its own af-mcp, opens
//! what installs it, and connects the AI tools. The page names a tool or a
//! file, never a path; both programs, `af-desktop` and `af-connect-app`,
//! answer with these.

use crate::setup::{self, AgentFile, AgentServer};
use crate::{Done, Found, Places, Refused, TOOLS, Tool};
use std::path::{Path, PathBuf};

/// af-mcp beside this program, with the bundle and the plugin in
/// `resources`, the package's folder of resources (DI8, DI10, DI11).
pub fn server(resources: Option<&Path>) -> Option<AgentServer> {
    let exe = std::env::current_exe().ok()?;
    // The AppImage runtime's: the file and its mount (DI10).
    let file = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let mount = std::env::var_os("APPDIR").map(PathBuf::from);
    let appimage = file.as_deref().zip(mount.as_deref());
    setup::agent_server(&exe, resources, appimage)
}

/// Opens `which` of what `server` has, with the system's own program.
///
/// On a thread of its own: a file no program is set for has Windows ask
/// the user which, and ShellExecute waits for that answer, which must hold
/// neither the window nor the page's commands. The answer waits a moment
/// for it: Windows' ShellExecute and macOS's `open` say whether a program
/// took the file; on Linux `xdg-open` may run the program in the
/// foreground, so it is started and not waited for. Still asking after
/// that moment is taken as opened: the system is asking the user.
pub fn open(server: Option<&AgentServer>, which: AgentFile) -> Result<(), &'static str> {
    let path = setup::agent_file(server.ok_or("agent-file-missing")?, which)?;
    open_with_the_system(path)
}

/// Opens `path`, a file or an address of this program's own choosing, as
/// [`open`] does.
pub fn open_with_the_system(path: String) -> Result<(), &'static str> {
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("open-agent-file".to_owned())
        .spawn(move || {
            let opened = if cfg!(target_os = "macos") {
                ::open::that(&path)
            } else {
                ::open::that_detached(&path)
            };
            let _ = answer.send(opened.is_ok());
        })
        .map_err(|_| "agent-file-unopened")?;
    match answered.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(true) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Ok(false) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err("agent-file-unopened")
        }
    }
}

/// One look or change at a time: each reads a tool's settings whole.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The user's folders and this program's af-mcp, for `act`; none where
/// af-mcp is not there or its place does not last (DI10): a tool would keep
/// a path that goes.
fn with_tools<T>(server: Option<AgentServer>, act: impl FnOnce(&Places, &Path) -> T) -> Option<T> {
    let server = server.filter(|at| at.found && at.temporary.is_none())?;
    let places = Places::of_this_user()?;
    // Nothing is kept behind the lock, so one a panic left is as good.
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // A path that is not text was given another here: not af-mcp's.
    let af_mcp = Path::new(&server.path);
    af_mcp.is_file().then(|| act(&places, af_mcp))
}

/// How each AI tool on this computer that can be connected is set up
/// (#1619, DI16); none where this program's af-mcp cannot be given. Claude
/// Desktop has no Linux version.
pub fn tools(server: Option<AgentServer>) -> Vec<Found> {
    with_tools(server, |places, af_mcp| {
        TOOLS
            .into_iter()
            .filter(|tool| !(cfg!(target_os = "linux") && *tool == Tool::ClaudeDesktop))
            .map(|tool| crate::look(tool, places, af_mcp))
            .collect()
    })
    .unwrap_or_default()
}

/// Has `tool` start this program's af-mcp, as the user confirmed. `seen` is
/// the word given for the entry they were shown, only compared with that of
/// the one there now.
pub fn connect(
    server: Option<AgentServer>,
    tool: Tool,
    seen: Option<&str>,
) -> Result<Done, String> {
    with_tools(server, |places, af_mcp| {
        crate::connect(tool, places, af_mcp, seen)
    })
    .unwrap_or(Err(Refused::Nothing))
    .map_err(|refused| refused.code().to_owned())
}

/// Takes this program's af-mcp out of `tool`, as [`connect`] puts it in.
pub fn disconnect(
    server: Option<AgentServer>,
    tool: Tool,
    seen: Option<&str>,
) -> Result<Done, String> {
    with_tools(server, |places, af_mcp| {
        crate::disconnect(tool, places, af_mcp, seen)
    })
    .unwrap_or(Err(Refused::Nothing))
    .map_err(|refused| refused.code().to_owned())
}

/// Takes this program's af-mcp out of every tool that starts it, as the
/// program is uninstalled; the exit code, 1 where one could not be. A
/// tool that starts another af-mcp, or has the bundle or the plugin, is
/// left as it is.
pub fn disconnect_all(server: Option<&AgentServer>) -> i32 {
    let failed = tools(server.cloned())
        .into_iter()
        .filter(|found| matches!(found.state, crate::State::Connected { .. }))
        .filter(|found| disconnect(server.cloned(), found.tool, found.entry.as_deref()).is_err())
        .count();
    i32::from(failed > 0)
}
