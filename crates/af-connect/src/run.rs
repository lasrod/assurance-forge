//! Claude Code's own commands, which change its settings while its sessions
//! run. No shell: the program and its arguments, as a list.

use crate::{Entry, NAME, Places, Refused};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long one command may take before it is stopped.
const LONGEST: Duration = Duration::from_secs(30);

/// Has Claude Code, at `claude`, start `program` with `args` for this user,
/// in place of `old`; or takes `old` out where there is no program. Where
/// adding fails once the old one is out, the old one is put back.
pub(crate) fn claude_code(
    claude: &Path,
    places: &Places,
    old: Option<&Entry>,
    program: Option<&str>,
    args: &[String],
) -> Result<(), Refused> {
    let run = |arguments: &[&str]| run(claude, places, arguments);
    if old.is_some() {
        run(&["mcp", "remove", "-s", "user", NAME])?;
    }
    let Some(program) = program else {
        return Ok(());
    };
    let mut add = vec!["mcp", "add", "-s", "user", NAME, "--", program];
    add.extend(args.iter().map(String::as_str));
    run(&add).inspect_err(|_| {
        if let Some(json) = old.and_then(|old| old.json.as_ref()) {
            let _ = run(&["mcp", "add-json", "-s", "user", NAME, &json.to_string()]);
        }
    })
}

fn run(claude: &Path, places: &Places, arguments: &[&str]) -> Result<(), Refused> {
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
    let mut child = command.spawn().map_err(|_| Refused::Command)?;
    let until = Instant::now() + LONGEST;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            Ok(Some(_)) => return Err(Refused::Command),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Refused::Command);
            }
        }
    }
}
