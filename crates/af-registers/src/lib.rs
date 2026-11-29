//! The case's registers (milestone 3, steps 2 and 3;
//! `docs/roadmap/milestone-3-evidence.md`).
//!
//! - [`evidence`]: each piece of evidence, what it supports and challenges,
//!   what it cites and where it is (EV1 to EV6, EV8; V1 to V4 of the mapping
//!   record).
//!
//! It reads the GSN view and the document; it does no I/O.

pub mod evidence;
