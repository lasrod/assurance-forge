//! Repository checks and tasks, run with `cargo xtask` (the alias is in
//! `.cargo/config.toml`). Each reads files of the repository and builds
//! nothing else, so CI can run it in seconds: the capability file, and the
//! bundle and plugin that carry an af-mcp built before (`distribution`).

pub mod capabilities;
pub mod distribution;
