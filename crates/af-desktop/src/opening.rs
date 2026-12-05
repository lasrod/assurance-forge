//! An open's phases and its Cancel on the desktop (RS8 and RS9 of
//! `docs/roadmap/responsiveness.md`).
//!
//! The page numbers each open it asks for with a ticket of its own making.
//! As the open runs on the commands' thread, each of its phases is sent to
//! the page as the event [`PHASE_EVENT`], with that ticket and the file's
//! name, so the page shows what the core is doing, a file chosen in the
//! open dialog too, whose name the page does not know before. The page's
//! Cancel is `cancel_open`, which runs on the main thread ([`ON_MAIN`]) and
//! so is not queued behind the open it cancels: it records the ticket in
//! [`Cancels`], and the open reads it between its phases and refuses itself
//! with `AF-OPEN-004`, leaving nothing open.
//!
//! [`ON_MAIN`]: crate::off_main::ON_MAIN

use std::sync::Mutex;

use af_api::OpenWatch;
use af_api::contract::OpenPhase;
use serde::Serialize;

/// The event an open's phase is sent to the page as.
pub const PHASE_EVENT: &str = "af-open-phase";

/// The header the page names an open's ticket in, for the open of bytes
/// it read itself, whose body is the bytes.
pub const TICKET_HEADER: &str = "x-open-ticket";

/// What the page is told as an open's phase starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhaseTold {
    /// The ticket the page gave the open.
    pub ticket: String,
    pub phase: OpenPhase,
    /// The name of the file being opened, when the shell knows it.
    pub name: Option<String>,
}

/// The open the page last cancelled, by its ticket: set from the main
/// thread, read by the open on the commands' thread.
#[derive(Debug, Default)]
pub struct Cancels {
    cancelled: Mutex<Option<String>>,
}

impl Cancels {
    /// The page cancels the open it numbered `ticket`, whether it is
    /// running now or still waits its turn.
    pub fn cancel(&self, ticket: String) {
        if let Ok(mut cancelled) = self.cancelled.lock() {
            *cancelled = Some(ticket);
        }
    }

    /// Whether the page cancelled the open numbered `ticket`.
    pub fn is_cancelled(&self, ticket: &str) -> bool {
        self.cancelled
            .lock()
            .is_ok_and(|cancelled| cancelled.as_deref() == Some(ticket))
    }
}

/// An open as the desktop watches it: each phase given to `tell` for the
/// page, and the page's Cancel read from `cancels`. An open without a
/// ticket (the page did not number it) is told to no one and never
/// cancelled.
pub struct Watch<'a, F: FnMut(PhaseTold)> {
    ticket: Option<String>,
    name: Option<String>,
    cancels: &'a Cancels,
    tell: F,
}

impl<'a, F: FnMut(PhaseTold)> Watch<'a, F> {
    pub fn new(
        ticket: Option<String>,
        name: Option<String>,
        cancels: &'a Cancels,
        tell: F,
    ) -> Self {
        Self {
            ticket,
            name,
            cancels,
            tell,
        }
    }
}

impl<F: FnMut(PhaseTold)> OpenWatch for Watch<'_, F> {
    fn phase(&mut self, phase: OpenPhase) {
        if let Some(ticket) = &self.ticket {
            (self.tell)(PhaseTold {
                ticket: ticket.clone(),
                phase,
                name: self.name.clone(),
            });
        }
    }

    fn cancelled(&mut self) -> bool {
        self.ticket
            .as_deref()
            .is_some_and(|ticket| self.cancels.is_cancelled(ticket))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_open_of_the_ticket_cancelled_is_cancelled() {
        let cancels = Cancels::default();
        let mut told = Vec::new();
        let mut first = Watch::new(Some("a".to_owned()), None, &cancels, |phase| {
            told.push(phase);
        });
        assert!(!first.cancelled());
        cancels.cancel("b".to_owned());
        assert!(!first.cancelled(), "another open's Cancel");
        cancels.cancel("a".to_owned());
        assert!(first.cancelled());
        first.phase(OpenPhase::Reading);
        let mut unnumbered = Watch::new(None, None, &cancels, |_| panic!("told"));
        unnumbered.phase(OpenPhase::Reading);
        assert!(!unnumbered.cancelled());
        assert_eq!(
            told,
            [PhaseTold {
                ticket: "a".to_owned(),
                phase: OpenPhase::Reading,
                name: None
            }]
        );
    }
}
