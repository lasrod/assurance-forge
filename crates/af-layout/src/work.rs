//! How much a layout may still do: so that a small case of a shape made to be
//! slow does not hold the application (FL2 of
//! `docs/security/threat-model.md`).

use std::cell::Cell;

/// The work a layout may do at one thing, over all its passes. It is counted
/// and not timed, so a case is drawn the same on every machine.
pub(crate) struct Work {
    spent: Cell<u64>,
    most: u64,
}

impl Work {
    pub(crate) fn new(most: u64) -> Self {
        Work {
            spent: Cell::new(0),
            most,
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
    pub(crate) fn parts(nodes: usize) -> [Self; 2] {
        let routing = Work::of(nodes);
        let placing = Work::new(routing.most / 5);
        [routing, placing]
    }

    /// Counts `more` done, and says whether any may still be. Once none may,
    /// nothing more is done, nor counted.
    pub(crate) fn spend(&self, more: usize) -> bool {
        if self.spent.get() > self.most {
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
