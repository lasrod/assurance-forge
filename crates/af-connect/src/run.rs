//! Claude Code's own commands, which change its settings while its sessions
//! run. No shell: the program and its arguments, as a list.

use crate::{NAME, Places};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long one command may take before it is stopped.
const LONGEST: Duration = Duration::from_secs(30);

/// Takes our entry out of the user's settings.
pub(crate) fn remove(claude: &Path, places: &Places) {
    run(claude, places, &["mcp", "remove", "-s", "user", NAME]);
}

/// Has Claude Code start `program` with `args`, for this user.
pub(crate) fn add(claude: &Path, places: &Places, program: &str, args: &[String]) {
    let mut add = vec!["mcp", "add", "-s", "user", NAME, "--", program];
    add.extend(args.iter().map(String::as_str));
    run(claude, places, &add);
}

/// Puts back an entry as it was. All of it is on the command line, where
/// other programs may read it: only for one that is [`crate::Entry::plain`].
pub(crate) fn add_json(claude: &Path, places: &Places, entry: &serde_json::Value) {
    let entry = entry.to_string();
    run(
        claude,
        places,
        &["mcp", "add-json", "-s", "user", NAME, &entry],
    );
}

/// Runs it, and waits for it to end. What it came to is read from the
/// settings: one that failed may have changed them, and one that did not may
/// not have.
fn run(claude: &Path, places: &Places, arguments: &[&str]) {
    let mut command = Command::new(claude);
    command
        .args(arguments)
        // The user's own settings, not those of a folder this runs in.
        .current_dir(&places.home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let Ok(mut child) = command.spawn() else {
        return;
    };
    let until = Instant::now() + LONGEST;
    while matches!(child.try_wait(), Ok(None)) {
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
