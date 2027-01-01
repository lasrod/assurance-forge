//! The Safety Case Core Guidelines (milestone 3, step 5;
//! `docs/roadmap/milestone-3-sccg.md`).
//!
//! - [`catalogue`]: SCCG 0.19.0, built in from the submodule's
//!   `dist/sccg.full.json` (SG1, SG2), read once and checked as the contract
//!   requires.
//! - [`mod@roles`]: the SCCG element role of a node of the GSN view, and the one
//!   review profile that role chooses (SG3).
//! - [`prechecks`]: SCCG's deterministic pre-checks, as candidates (SG6,
//!   SG7).
//!
//! It does no I/O: the catalogue is in the binary.

pub mod catalogue;
mod markers;
pub mod prechecks;
pub mod roles;

pub use catalogue::{Catalogue, CatalogueError, built_in, built_in_source, read};
pub use roles::{Role, described, profile_of, role, roles};
