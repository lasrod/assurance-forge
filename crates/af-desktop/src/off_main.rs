//! Where the page's commands run: on a thread of their own, off the
//! application's main thread (the responsiveness plan, RS4 and P4).
//!
//! Tauri runs a command that is not `async` on the main thread, where the
//! window's events are handled: while the core works there, the window
//! cannot be moved, resized or closed. Here every command the page invokes
//! is handed, as it arrives, to one thread that runs them one after another
//! in that order. The main thread only queues it and goes back to the
//! window.
//!
//! One thread, in order of arrival, rather than each command `async` with
//! its core call on a blocking thread: Tauri starts an `async` command on its
//! runtime before any of it runs, so two commands the page sent one after
//! the other could take the lock in either order, a read before the edit
//! the page sent ahead of it. The queue keeps the order the main thread gave
//! them. The lock (`Mutex<Desktop>`) is kept: it still orders the page's
//! commands and an agent's calls over the link, which come on af-link's
//! threads. The commands that are `async` already (the dialogs, Save) start
//! from this thread as they did from the main thread, and run on Tauri's
//! runtime.
//!
//! [`ON_MAIN`] lists the commands still run on the main thread, and why.

use std::sync::Arc;
use std::sync::mpsc::{self, Sender};

use tauri::Runtime;
use tauri::ipc::Invoke;

use crate::security_log::{Entry, SecurityLog};

/// The commands still run on the main thread as they arrive.
///
/// `close_heard` pairs with the window's close (`CloseHold`), which the main
/// thread handles: the page says it heard a close held for it, and the next
/// close must see that at once. Queued behind a long call, a second click
/// on the window's close button would find the first close unheard and
/// close the window without asking about changes not saved. It takes no
/// lock and does nothing but set a flag.
///
/// `cancel_open` is the page's Cancel of an open (RS8): queued, it would
/// run only once the open it cancels had ended. It takes no lock and does
/// nothing but record the open's ticket, which the open reads between its
/// phases (`opening`).
pub const ON_MAIN: [&str; 2] = ["close_heard", "cancel_open"];

/// A thread that runs what it is given one at a time, in the order given.
pub struct Queue<T: Send + 'static> {
    sender: Sender<T>,
}

impl<T: Send + 'static> Queue<T> {
    /// Starts the thread, named `name`, which runs `run` on each item.
    ///
    /// # Errors
    ///
    /// When the system cannot start a thread.
    pub fn start(name: &str, run: impl Fn(T) + Send + 'static) -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::channel::<T>();
        std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                for item in receiver {
                    run(item);
                }
            })?;
        Ok(Self { sender })
    }

    /// Queues `item` behind the ones given before it. Gives it back when the
    /// thread has ended.
    ///
    /// # Errors
    ///
    /// The item, when the thread is no longer there to run it.
    pub fn push(&self, item: T) -> Result<(), T> {
        self.sender.send(item).map_err(|error| error.0)
    }
}

/// `handler`, the commands as `tauri::generate_handler!` makes them, run on
/// a thread of their own in the order they arrive, but for [`ON_MAIN`].
/// Should that thread not start, or end, the commands run where Tauri runs
/// them, as before. A command that panics there is written to `log`.
pub fn off_main_thread<R, F>(
    handler: F,
    log: SecurityLog,
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static
where
    R: Runtime,
    F: Fn(Invoke<R>) -> bool + Send + Sync + 'static,
{
    let handler = Arc::new(handler);
    let runs = Arc::clone(&handler);
    let queue = Queue::start("af-commands", move |invoke: Invoke<R>| {
        run(&*runs, invoke, &log);
    })
    .ok();
    move |invoke: Invoke<R>| {
        if ON_MAIN.contains(&invoke.message.command()) {
            return handler(invoke);
        }
        match &queue {
            Some(queue) => match queue.push(invoke) {
                Ok(()) => true,
                Err(invoke) => handler(invoke),
            },
            None => handler(invoke),
        }
    }
}

/// Runs one command on the queue's thread. A command that is not one of
/// `handler`'s is refused as Tauri refuses it. A command that panics is
/// refused with `core-poisoned`, the code the commands after it answer, as
/// the lock it held is poisoned, and written to the security event log by
/// its name, where the panic began and its message when it is fixed text
/// (AF-SEC-016, V16.3.4); the thread goes on to the next. No new code for
/// the page: a panic on the main thread ended the application.
fn run<R: Runtime>(
    handler: &(dyn Fn(Invoke<R>) -> bool + Send + Sync),
    invoke: Invoke<R>,
    log: &SecurityLog,
) {
    let resolver = invoke.resolver.clone();
    let command = invoke.message.command().to_owned();
    match af_link::panics::catch(|| handler(invoke)) {
        Ok(true) => {}
        Ok(false) => resolver.reject(format!("Command {command} not found")),
        Err(caught) => {
            log.record(Entry::command_panicked(&command, &caught));
            resolver.reject("core-poisoned");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};

    #[test]
    fn items_run_on_another_thread_in_the_order_given() {
        let (done, results) = channel();
        let queue = Queue::start("test-queue", move |item: u32| {
            done.send((item, std::thread::current().id())).unwrap();
        })
        .unwrap();
        for item in 0..200 {
            queue.push(item).unwrap();
        }
        let ran: Vec<_> = (0..200)
            .map(|_| results.recv_timeout(Duration::from_secs(10)).unwrap())
            .collect();
        let items: Vec<u32> = ran.iter().map(|(item, _)| *item).collect();
        assert_eq!(items, (0..200).collect::<Vec<_>>());
        let here = std::thread::current().id();
        assert!(ran.iter().all(|(_, thread)| *thread != here));
    }

    #[test]
    fn a_long_item_does_not_hold_the_one_who_queues_it() {
        // What the window gets: the main thread queues a long call and is
        // free at once; what comes after waits its turn behind it.
        let (done, results) = channel();
        let order = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&order);
        let queue = Queue::start("test-long", move |item: u64| {
            std::thread::sleep(Duration::from_millis(item));
            seen.lock().unwrap().push(item);
            done.send(()).unwrap();
        })
        .unwrap();
        let start = Instant::now();
        queue.push(500).unwrap();
        queue.push(0).unwrap();
        assert!(start.elapsed() < Duration::from_millis(100));
        for _ in 0..2 {
            results.recv_timeout(Duration::from_secs(10)).unwrap();
        }
        assert_eq!(*order.lock().unwrap(), [500, 0]);
    }

    #[test]
    fn an_item_is_given_back_once_the_thread_has_ended() {
        let queue = Queue::start("test-ended", |_: u32| panic!("ends the thread")).unwrap();
        queue.push(1).unwrap();
        // The thread ends with its panic; the item after comes back.
        let start = Instant::now();
        loop {
            match queue.push(2) {
                Err(item) => {
                    assert_eq!(item, 2);
                    break;
                }
                Ok(()) => {
                    assert!(start.elapsed() < Duration::from_secs(10));
                    std::thread::yield_now();
                }
            }
        }
    }
}
