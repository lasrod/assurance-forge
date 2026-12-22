//! The case's registers (milestone 3, steps 2 and 3;
//! `docs/roadmap/milestone-3-evidence.md`).
//!
//! - [`evidence`]: each piece of evidence, what it supports and challenges,
//!   what it cites and where it is (EV1 to EV6, EV8; V1 to V4 of the mapping
//!   record).
//! - [`edit`]: a piece of evidence given a location, changed and cleared
//!   (EV7, EV9; W45 and W46).
//! - [`covers`]: what a report examined, each at a version, read and
//!   recorded (WC1 to WC3 of `docs/roadmap/change-impact.md`; V37 and W106).
//! - [`cse`]: each pairing of a piece of evidence with a claim it supports or
//!   challenges, the relationship that carries it and its assurance claim
//!   points (CS1 to CS4; V5 to V8).
//! - [`problems`]: the registers' problems, AF-REG-001 to 003 and 005 (step 4).
//!
//! It reads the GSN view and the document, and changes the document only
//! through `sacm::edit`; it does no I/O.

pub mod covers;
pub mod cse;
pub mod edit;
pub mod evidence;
pub mod problems;
