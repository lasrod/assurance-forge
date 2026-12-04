//! The lookups as they were before H4's indexes, kept to check that every
//! answer is the same through them (P3 of `docs/roadmap/responsiveness.md`):
//! within [`with`], each node is searched for in the view's
//! order, as before.

use std::cell::Cell;

thread_local! {
    static SEARCHING: Cell<bool> = const { Cell::new(false) };
}

/// Whether the lookups search, as before the indexes.
pub(crate) fn searching() -> bool {
    SEARCHING.with(Cell::get)
}

/// `run`, with every lookup searching as before the indexes.
pub(crate) fn with<T>(run: impl FnOnce() -> T) -> T {
    SEARCHING.with(|searching| searching.set(true));
    let answer = run();
    SEARCHING.with(|searching| searching.set(false));
    answer
}
