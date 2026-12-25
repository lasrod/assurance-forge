//! Repository checks and tasks, run with `cargo xtask` (the alias is in
//! `.cargo/config.toml`). Each reads files of the repository, so CI can run
//! it in a minute or less: the capability file, the changelog's fragments
//! (`changelog`), the bundle and plugin that
//! carry an af-mcp built before (`distribution`), and the MCP reference
//! page, made from `af-agent` (`mcp_reference`); and the samples rebuilt by the interface's own
//! commands (`rebuild`), with `af-rebuild`; and the SCCG catalogue checked
//! against its release's attestation and hashes (`sccg_verify`); and the
//! crates against the boundaries recorded for them (`architecture`); what a commit
//! asks to be looked at again in the security case (`assurance`); the pages of
//! test results that case cites (`results`); and what a
//! contributor runs: what the machine lacks, and the checks CI runs
//! (`develop`, `areas`).

pub mod architecture;
pub mod areas;
pub mod assurance;
pub mod capabilities;
pub mod changelog;
pub mod develop;
pub mod distribution;
pub mod licences;
pub mod mcp_reference;
pub mod plugin_repository;
pub mod rebuild;
pub mod results;
pub mod sccg_verify;
