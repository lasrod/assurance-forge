//! Repository checks, run with `cargo xtask` (the alias is in
//! `.cargo/config.toml`). Each reads files of the repository and builds
//! nothing else, so CI can run it in seconds.

pub mod capabilities;
