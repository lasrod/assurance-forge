//! A panic caught where a shell runs a command (ASVS 5.0 V16.3.4, #920):
//! the page's commands and an agent's calls in af-desktop, an agent's tool
//! calls in af-mcp. The shell refuses the command with a code and goes on,
//! and logs what [`Caught`] says in the log the user keeps: af-desktop's
//! security event log, af-mcp's standard error.
//!
//! What is kept is what cannot carry a case's text, which no log holds
//! (the threat model's "Logs"): the place in the source where the panic
//! began, and its message only when Rust hands it over as fixed text: a
//! `panic!`, `unreachable!` or `assert!` with a literal and nothing to
//! format, an `unwrap` of `None`, an overflow. Every other message is not
//! kept: one formatted as the program ran (a `Result`'s `unwrap`, an index
//! past the end, a `panic!` with arguments) may quote what the case says,
//! and an `expect` hands even a literal over as formatted text, which
//! cannot be told apart from the rest.
//!
//! The place comes from a panic hook, set once for the process the first
//! time [`catch`] or [`set_uncaught`] runs, which hands it to the thread
//! that panicked. Inside [`catch`] the hook prints nothing in a release
//! build, so that the message withheld is not written to standard error
//! instead; a debug build, the developer's own, prints it as Rust does.
//! A panic outside [`catch`] (an `async` command of the desktop on Tauri's
//! runtime, a thread of its own) goes to the shell's [`set_uncaught`].
//! Should that not record it (the log not kept yet, its folder missing, or
//! the log being written on the thread that panicked), its place and kept
//! message are printed on standard error as one line, so that it is never
//! lost; a debug build prints Rust's own as well. With none set, it is
//! printed as before.

use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Once, OnceLock};

/// What a caught panic tells the log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caught {
    /// Where in the source it began, file, line and column: as the build
    /// named the file for the workspace's own (`crates/af-api/src/lib.rs`),
    /// from the crate's own folder for a dependency's
    /// (`roxmltree-0.20.0/src/lib.rs`), never the folder it was built in.
    pub at: Option<String>,
    /// Its message, when Rust hands it over as fixed text (see the
    /// module); `None` otherwise.
    pub message: Option<String>,
}

/// What hears a panic outside [`catch`]: whether it recorded it.
type Uncaught = Box<dyn Fn(&Caught) -> bool + Send + Sync>;

thread_local! {
    /// The place of this thread's last panic, from the hook.
    static AT: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Whether this thread runs inside [`catch`].
    static CATCHING: Cell<bool> = const { Cell::new(false) };
}

static HOOK: Once = Once::new();
static UNCAUGHT: OnceLock<Uncaught> = OnceLock::new();

/// `file` as a log may hold it: a path of the build machine's (a
/// dependency's, under Cargo's registry or a git checkout, or one built
/// from an absolute path) cut to the crate's folder onwards, so that no
/// user's folder or name is written.
fn place(file: &str) -> String {
    let file = file.replace('\\', "/");
    let absolute = file.starts_with('/') || file.as_bytes().get(1) == Some(&b':');
    if !absolute {
        return file;
    }
    // `.../registry/src/<index>/<crate>-<version>/src/lib.rs`: from the
    // crate's folder.
    if let Some(at) = file.find("/registry/src/") {
        let rest = &file[at + "/registry/src/".len()..];
        return rest
            .split_once('/')
            .map_or(rest, |(_, kept)| kept)
            .to_owned();
    }
    // `.../git/checkouts/<repository>/<commit>/src/lib.rs`: the
    // repository's folder, and the path from the commit's onwards.
    if let Some(at) = file.find("/git/checkouts/") {
        let rest = &file[at + "/git/checkouts/".len()..];
        let mut parts = rest.splitn(3, '/');
        return match (parts.next(), parts.next(), parts.next()) {
            (Some(repository), Some(_commit), Some(path)) => format!("{repository}/{path}"),
            _ => rest.to_owned(),
        };
    }
    // Anything else absolute, the standard library's among them: its last
    // three parts.
    let parts: Vec<&str> = file.rsplitn(4, '/').collect();
    parts
        .iter()
        .take(3)
        .rev()
        .copied()
        .collect::<Vec<_>>()
        .join("/")
}

/// The message of a panic's `payload`, when Rust hands it over as fixed
/// text.
fn written(payload: &(dyn std::any::Any + Send)) -> Option<String> {
    payload
        .downcast_ref::<&'static str>()
        .map(|message| (*message).to_owned())
}

/// Sets the hook, once for the process, before the one there was: it notes
/// the place on the thread that panicked; inside [`catch`] a release build
/// prints nothing; outside it, the panic goes to [`set_uncaught`]'s.
fn hook() {
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let at = info
                .location()
                .map(|at| format!("{}:{}:{}", place(at.file()), at.line(), at.column()));
            let caught = CATCHING.try_with(Cell::get).unwrap_or(false);
            if caught {
                let _ = AT.try_with(|place| *place.borrow_mut() = at);
                if cfg!(debug_assertions) {
                    before(info);
                }
                return;
            }
            match UNCAUGHT.get() {
                Some(uncaught) => {
                    let caught = Caught {
                        at,
                        message: written(info.payload()),
                    };
                    if !uncaught(&caught) {
                        eprintln!("{}", unheard(&caught));
                    }
                    if cfg!(debug_assertions) {
                        before(info);
                    }
                }
                None => before(info),
            }
        }));
    });
}

/// The line written on standard error of a panic outside [`catch`] that
/// the shell's [`set_uncaught`] did not record: its place, and its message
/// when kept, quoted, escaped and cut, so that it is one line.
#[must_use]
pub fn unheard(caught: &Caught) -> String {
    let at = caught.at.as_deref().unwrap_or("a place not told");
    let message = caught.message.as_deref().map_or_else(
        || "its message not kept".to_owned(),
        |message| {
            let kept: String = message.chars().take(256).collect();
            format!("{kept:?}")
        },
    );
    format!("panicked at {at:?}: {message}")
}

/// Has `uncaught` hear each panic outside [`catch`], with what it tells,
/// from now on: the shell writes it to its log, and answers whether it did;
/// when it did not, [`unheard`]'s line is printed instead. The first one
/// set stays. It runs inside the panic hook, on the thread that panicked,
/// so it must not wait on a lock that thread may hold.
pub fn set_uncaught(uncaught: impl Fn(&Caught) -> bool + Send + Sync + 'static) {
    let _ = UNCAUGHT.set(Box::new(uncaught));
    hook();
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
        message: written(payload.as_ref()),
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
        // Fixed text, but an `expect` hands it over formatted: not kept,
        // as the module says; an `unwrap` of `None` is.
        let caught = catch(|| std::hint::black_box(None::<u8>).expect("fixed")).unwrap_err();
        assert_eq!(caught.message, None);
        let caught = catch(|| std::hint::black_box(None::<u8>).unwrap()).unwrap_err();
        assert!(
            caught
                .message
                .is_some_and(|message| message.contains("None"))
        );
    }

    #[test]
    fn a_panic_not_recorded_is_one_line_with_its_place() {
        let line = unheard(&Caught {
            at: Some("crates/af-api/src/lib.rs:1:2".to_owned()),
            message: Some("two\nlines".to_owned()),
        });
        assert_eq!(
            line,
            r#"panicked at "crates/af-api/src/lib.rs:1:2": "two\nlines""#
        );
        assert_eq!(
            unheard(&Caught::default()),
            r#"panicked at "a place not told": its message not kept"#
        );
    }

    #[test]
    fn a_place_names_no_folder_of_the_build_machine() {
        assert_eq!(
            place("crates\\af-api\\src\\lib.rs"),
            "crates/af-api/src/lib.rs"
        );
        assert_eq!(
            place(
                "C:\\Users\\someone\\.cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\roxmltree-0.20.0\\src\\lib.rs"
            ),
            "roxmltree-0.20.0/src/lib.rs"
        );
        assert_eq!(
            place("/home/someone/.cargo/git/checkouts/sacm-0123/abcdef0/src/xmi.rs"),
            "sacm-0123/src/xmi.rs"
        );
        assert_eq!(
            place("/rustc/0ef1bc38/library/core/src/result.rs"),
            "core/src/result.rs"
        );
    }

    #[test]
    fn a_place_is_not_carried_over_to_the_next_catch() {
        let _ = catch(|| -> u32 { panic!("first") });
        assert_eq!(catch(|| 1), Ok(1));
        let caught = catch(|| -> u32 { panic!("second") }).unwrap_err();
        assert_eq!(caught.message.as_deref(), Some("second"));
    }
}
