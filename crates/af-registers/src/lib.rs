//! The case's registers (milestone 3, steps 2 and 3;
//! `docs/roadmap/milestone-3-evidence.md`).
//!
//! - [`evidence`]: each piece of evidence, what it supports and challenges,
//!   what it cites and where it is (EV1 to EV6, EV8; V1 to V4 of the mapping
//!   record).
//! - [`edit`]: a piece of evidence given a location, changed and cleared
//!   (EV7, EV9; W45 and W46).
//!
//! It reads the GSN view and the document, and changes the document only
//! through `sacm::edit`; it does no I/O.

pub mod edit;
pub mod evidence;
