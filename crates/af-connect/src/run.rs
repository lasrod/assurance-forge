//! Claude Code's own commands, which change its settings while its sessions
//! run. No shell: the program and its arguments, as a list.

use crate::{NAME, Places};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long one command may take before it is stopped.
const LONGEST: Duration = Duration::from_secs(30);

/// Takes our entry out of the user's settings. Whether the command is over,
/// as for each here.
pub(crate) fn remove(claude: &Path, places: &Places) -> bool {
    run(claude, places, &["mcp", "remove", "-s", "user", NAME])
}

/// Has Claude Code start `program` with `args`, for this user.
pub(crate) fn add(claude: &Path, places: &Places, program: &str, args: &[String]) -> bool {
    let mut add = vec!["mcp", "add", "-s", "user", NAME, "--", program];
    add.extend(args.iter().map(String::as_str));
    run(claude, places, &add)
}

/// Puts back an entry as it was. All of it is on the command line, where
/// other programs may read it: only for what [`crate::Entry::plain`] gives.
pub(crate) fn add_json(claude: &Path, places: &Places, entry: &serde_json::Value) -> bool {
    let entry = entry.to_string();
    run(
        claude,
        places,
        &["mcp", "add-json", "-s", "user", NAME, &entry],
    )
}

/// Runs it, and waits for it to end: false where it may still run. What it
/// came to is read from the settings: one that failed may have changed them,
/// and one that did not may not have.
fn run(claude: &Path, places: &Places, arguments: &[&str]) -> bool {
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
        return true;
    };
    ended(&mut child, LONGEST)
}

/// A command that runs, as [`ended`] looks at it.
trait Running {
    /// Whether it has ended.
    fn over(&mut self) -> std::io::Result<bool>;
    /// Stops it, and waits until it has.
    fn stop(&mut self) -> std::io::Result<()>;
}

impl Running for Child {
    fn over(&mut self) -> std::io::Result<bool> {
        self.try_wait().map(|status| status.is_some())
    }

    fn stop(&mut self) -> std::io::Result<()> {
        // It may have ended just now, and what cannot be stopped is not
        // waited for.
        self.kill()?;
        self.wait().map(drop)
    }
}

/// Waits for `command` to end, `longest` at most, and then stops it: false
/// where neither is known. One whose state cannot be read is not taken as
/// ended, as the next would run beside it.
fn ended(command: &mut impl Running, longest: Duration) -> bool {
    let until = Instant::now() + longest;
    loop {
        if matches!(command.over(), Ok(true)) {
            return true;
        }
        if Instant::now() >= until {
            return command.stop().is_ok();
        }
        std::thread::sleep(Duration::from_millis(50).min(longest));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command whose state is read as `states` say, and then not at all.
    struct Made {
        states: Vec<Option<bool>>,
        stops: bool,
        stopped: u32,
    }

    impl Running for Made {
        fn over(&mut self) -> std::io::Result<bool> {
            let state = self.states.pop().flatten();
            state.ok_or_else(|| std::io::Error::other("not known"))
        }

        fn stop(&mut self) -> std::io::Result<()> {
            self.stopped += 1;
            if self.stops {
                Ok(())
            } else {
                Err(std::io::Error::other("not stopped"))
            }
        }
    }

    #[test]
    fn a_command_whose_state_cannot_be_read_is_not_taken_as_ended() {
        let made = |states: &[Option<bool>], stops| Made {
            states: states.iter().rev().copied().collect(),
            stops,
            stopped: 0,
        };
        // Read again, it has ended by itself.
        let mut command = made(&[None, Some(false), None, Some(true)], false);
        assert!(ended(&mut command, Duration::from_secs(20)));
        assert_eq!((command.states.len(), command.stopped), (0, 0));
        // Never read: stopped, and said to run still where it is not.
        for stops in [true, false] {
            let mut command = made(&[], stops);
            assert_eq!(ended(&mut command, Duration::from_millis(1)), stops);
            assert_eq!(command.stopped, 1);
        }
    }
}
