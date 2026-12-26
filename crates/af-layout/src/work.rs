//! How much a layout may still do, and whether the user has given it up: so
//! that a case of a shape made to be slow does not hold the application (FL2
//! of `docs/security/threat-model.md`).

use std::cell::Cell;

/// Whether a layout is to be given up, asked as it goes. The core has no
/// thread or clock of its own, so it asks by the work done, and once told to
/// stop does not ask again.
pub(crate) struct Stop<'a> {
    ask: &'a dyn Fn() -> bool,
    since: Cell<u64>,
    stopped: Cell<bool>,
}

/// How much work is done between two questions: some hundredths of a second.
const BETWEEN: u64 = 1_000_000;

impl<'a> Stop<'a> {
    pub(crate) fn new(ask: &'a dyn Fn() -> bool) -> Self {
        Stop {
            ask,
            since: Cell::new(0),
            stopped: Cell::new(false),
        }
    }

    /// Whether the layout has been told to stop.
    pub(crate) fn stopped(&self) -> bool {
        self.stopped.get()
    }

    /// Counts `more` done, asks if it is time to, and says whether to stop.
    pub(crate) fn after(&self, more: usize) -> bool {
        let since = self.since.get().saturating_add(more as u64);
        if since < BETWEEN || self.stopped.get() {
            self.since.set(since);
        } else {
            self.since.set(0);
            self.stopped.set((self.ask)());
        }
        self.stopped.get()
    }
}

/// The work a layout may do at one thing, over all its passes. It is counted
/// and not timed, so a case is drawn the same on every machine.
pub(crate) struct Work<'a> {
    spent: Cell<u64>,
    most: u64,
    stop: Option<&'a Stop<'a>>,
}

impl<'a> Work<'a> {
    pub(crate) fn new(most: u64) -> Self {
        Work {
            spent: Cell::new(0),
            most,
            stop: None,
        }
    }

    /// What a layout of `nodes` nodes may do: more for a larger case, which
    /// has more lines, each with further to go past more of the others.
    fn of(nodes: usize) -> Self {
        let nodes = nodes as u64;
        Work::new((BASE + PER_PAIR * nodes.saturating_mul(nodes)).min(MOST))
    }

    /// What each part of a layout of `nodes` nodes may do: routing its lines,
    /// and placing the points on them, where each count takes longer.
    /// Neither does any more once `stop` says so.
    pub(crate) fn parts(nodes: usize, stop: Option<&'a Stop<'a>>) -> [Self; 2] {
        let routing = Work::of(nodes);
        let placing = Work::new(routing.most / 5);
        [routing, placing].map(|work| Work { stop, ..work })
    }

    /// Counts `more` done, and says whether any may still be. Once none may,
    /// nothing more is done, nor counted.
    pub(crate) fn spend(&self, more: usize) -> bool {
        // Asked also once the work is spent: what is left to do of a large
        // case, a straight line for each of its lines, takes time too.
        let over = self.spent.get() > self.most;
        let done = if over { more.max(1000) } else { more };
        if self.stop.is_some_and(|stop| stop.after(done)) || over {
            return false;
        }
        self.spent.set(self.spent.get().saturating_add(more as u64));
        self.spent.get() <= self.most
    }

    #[cfg(test)]
    pub(crate) fn spent(&self) -> u64 {
        self.spent.get()
    }
}

/// What any case may take.
const BASE: u64 = 500_000_000;
/// And for each pair of its nodes.
const PER_PAIR: u64 = 300;
/// What no case may take more than.
const MOST: u64 = 3_000_000_000;
