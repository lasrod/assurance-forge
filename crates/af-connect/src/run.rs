//! Claude Code's own commands, which change its settings while its sessions
//! run. No shell: the program and its arguments, as a list.

use crate::{NAME, Places};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long one command may take before it is stopped.
const LONGEST: Duration = Duration::from_secs(30);

/// How long one that was stopped may take to be gone.
const STOPPING: Duration = Duration::from_secs(5);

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
    ended(&mut child, LONGEST, STOPPING)
}

/// A command that runs, as [`ended`] looks at it.
trait Running {
    /// Whether it has ended.
    fn over(&mut self) -> std::io::Result<bool>;
    /// Has it stopped, without waiting for that.
    fn stop(&mut self) -> std::io::Result<()>;
}

impl Running for Child {
    fn over(&mut self) -> std::io::Result<bool> {
        match self.try_wait() {
            Err(error) if no_child(&error) => Ok(true),
            state => state.map(|status| status.is_some()),
        }
    }

    fn stop(&mut self) -> std::io::Result<()> {
        self.kill()
    }
}

/// Whether `error` says that there is no such child any more (`ECHILD`, 10
/// on Linux and macOS): a program that ignores `SIGCHLD` gets no other
/// answer once it has ended.
fn no_child(error: &std::io::Error) -> bool {
    cfg!(unix) && error.raw_os_error() == Some(10)
}

/// Waits for `command` to end, `longest` at most, and then stops it and
/// waits `stopping` at most: false where it is not seen to have ended. One
/// whose state cannot be read is not taken as ended, as the next would run
/// beside it.
fn ended(command: &mut impl Running, longest: Duration, stopping: Duration) -> bool {
    over_within(command, longest) || {
        // It may have ended just now, and what cannot be stopped is not
        // waited for.
        let stopped = command.stop().is_ok();
        over_within(command, if stopped { stopping } else { Duration::ZERO })
    }
}

/// Whether `command` ends within `longest`.
fn over_within(command: &mut impl Running, longest: Duration) -> bool {
    let until = Instant::now() + longest;
    loop {
        if matches!(command.over(), Ok(true)) {
            return true;
        }
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50).min(left));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command whose state is read as `states` say, and then as `last`
    /// does; once stopped, as `after` does.
    struct Made {
        states: Vec<Option<bool>>,
        last: Option<bool>,
        after: Option<bool>,
        stops: bool,
        stopped: u32,
    }

    impl Running for Made {
        fn over(&mut self) -> std::io::Result<bool> {
            let last = if self.stopped > 0 {
                self.after
            } else {
                self.last
            };
            let state = self.states.pop().unwrap_or(last);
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

    const SHORT: Duration = Duration::from_millis(1);
    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn a_command_whose_state_cannot_be_read_is_not_taken_as_ended() {
        let made = |states: &[Option<bool>], after, stops| Made {
            states: states.iter().rev().copied().collect(),
            last: None,
            after,
            stops,
            stopped: 0,
        };
        // Read again, it has ended by itself.
        let mut command = made(&[None, Some(false), None, Some(true)], None, false);
        assert!(ended(&mut command, LONG, SHORT));
        assert_eq!((command.states.len(), command.stopped), (0, 0));
        // Never read: stopped, and said to run still where it is not seen
        // to have gone.
        for (after, stops) in [(Some(true), true), (None, true), (None, false)] {
            let mut command = made(&[], after, stops);
            assert_eq!(ended(&mut command, SHORT, SHORT), after.is_some());
            assert_eq!(command.stopped, 1);
        }
        // Ended just before it was to be stopped, which then fails.
        assert!(ended(&mut made(&[], Some(true), false), SHORT, LONG));
    }

    /// #1764: the wait for one that was stopped had no end.
    #[test]
    fn one_that_does_not_go_once_stopped_is_waited_for_a_moment_and_no_longer() {
        let mut command = Made {
            states: vec![],
            last: Some(false),
            after: Some(false),
            stops: true,
            stopped: 0,
        };
        let since = Instant::now();
        assert!(!ended(&mut command, SHORT, Duration::from_millis(120)));
        assert!((Duration::from_millis(120)..LONG).contains(&since.elapsed()));
        assert_eq!(command.stopped, 1);
    }

    #[test]
    fn a_child_that_is_no_more_has_ended() {
        let error = std::io::Error::from_raw_os_error;
        assert_eq!(no_child(&error(10)), cfg!(unix));
        assert!(!no_child(&error(4)));
    }
}
