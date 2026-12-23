//! af-changes: what a change to the product affects in a case (#1489, steps
//! 1 and 2 of `docs/roadmap/change-impact.md`). [`mod@file`] reads the change
//! file a user opens, which says at which version each component,
//! requirement or set of conditions now is; [`impact()`] compares it with the
//! versions the case says its reports examined.
//!
//! It never says that evidence is wrong, only that someone must look at it
//! again, and what the case or the file does not say is **not known**, never
//! the same. Derived at each read; nothing of it is stored in the case.

pub mod file;
pub mod impact;

pub use file::{ChangeFile, ChangedInput, Refusal, read};
pub use impact::{Compared, Impact, InputImpact, Line, ReportImpact, State, impact};
