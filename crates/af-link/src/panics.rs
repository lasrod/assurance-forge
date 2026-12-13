//! A panic caught where a shell runs a command (ASVS 5.0 V16.3.4, #920):
//! the page's commands and an agent's calls in af-desktop, an agent's tool
//! calls in af-mcp. The shell refuses the command with a code and goes on,
//! and logs what [`Caught`] says in the log the user keeps: af-desktop's
//! security event log, af-mcp's standard error.
//!
//! What is kept is what cannot carry a case's text, which no log holds
//! (the threat model's "Logs"): the place in the source where the panic
//! began, and its message only when that message is text written in the
//! code (`panic!("...")`, an `unwrap` of `None`, an overflow). A message
//! formatted as the program ran, such as an `expect` of an error or an
//! index past the end, may quote what the case says, and is not kept.
//!
//! The place comes from a panic hook, set once for the process the first
//! time [`catch`] runs, which hands it to the thread that panicked. Inside
//! [`catch`] the hook prints nothing in a release build, so that the
//! message withheld is not written to standard error instead; a debug
//! build, the developer's own, prints it as Rust does. A panic outside
//! [`catch`] is printed as before.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Once;

/// What a caught panic tells the log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caught {
    /// Where in the source it began: `crates/af-api/src/lib.rs:120:9`, the
    /// file as the build named it; never a path of the user's.
    pub at: Option<String>,
    /// Its message, when that is text written in the code; `None` when it
    /// was formatted as the program ran.
    pub message: Option<String>,
}

thread_local! {
    /// The place of this thread's last panic, from the hook.
    static AT: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Whether this thread runs inside [`catch`].
    static CATCHING: Cell<bool> = const { Cell::new(false) };
}

static HOOK: Once = Once::new();

/// Sets the hook, once for the process, before the one there was: it notes
/// the place on the thread that panicked, and inside [`catch`] in a release
/// build prints nothing.
fn hook() {
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let at = info
                .location()
                .map(|at| format!("{}:{}:{}", at.file(), at.line(), at.column()));
            let _ = AT.try_with(|place| *place.borrow_mut() = at);
            let caught = CATCHING.try_with(Cell::get).unwrap_or(false);
            if !caught || cfg!(debug_assertions) {
                before(info);
            }
        }));
    });
}

/// Runs `work`, and gives back what it returned, or what its panic tells.
///
/// # Errors
///
/// [`Caught`], when `work` panicked.
pub fn catch<T>(work: impl FnOnce() -> T) -> Result<T, Caught> {
    hook();
    let _ = AT.try_with(|place| place.borrow_mut().take());
    let outer = CATCHING
        .try_with(|catching| catching.replace(true))
        .unwrap_or(false);
    let ran = catch_unwind(AssertUnwindSafe(work));
    let _ = CATCHING.try_with(|catching| catching.set(outer));
    ran.map_err(|payload| Caught {
        at: AT
            .try_with(|place| place.borrow_mut().take())
            .ok()
            .flatten(),
        message: payload
            .downcast_ref::<&'static str>()
            .map(|message| (*message).to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_ran_is_given_back() {
        assert_eq!(catch(|| 7), Ok(7));
    }

    #[test]
    fn a_message_written_in_the_code_is_kept_with_its_place() {
        let caught = catch(|| -> u32 { panic!("a command that fails") }).unwrap_err();
        assert_eq!(caught.message.as_deref(), Some("a command that fails"));
        let at = caught.at.unwrap_or_default();
        assert!(at.contains("panics.rs:"), "{at}");
    }

    #[test]
    fn a_message_formatted_as_it_ran_is_not_kept() {
        let text = String::from("what the case says");
        let caught = catch(|| -> u32 { panic!("read {text}") }).unwrap_err();
        assert_eq!(caught.message, None);
        assert!(caught.at.is_some());
        let caught = catch(|| -> u8 {
            let held: Vec<u8> = Vec::new();
            held[std::hint::black_box(3)]
        })
        .unwrap_err();
        assert_eq!(caught.message, None);
    }

    #[test]
    fn a_place_is_not_carried_over_to_the_next_catch() {
        let _ = catch(|| -> u32 { panic!("first") });
        assert_eq!(catch(|| 1), Ok(1));
        let caught = catch(|| -> u32 { panic!("second") }).unwrap_err();
        assert_eq!(caught.message.as_deref(), Some("second"));
    }
}
