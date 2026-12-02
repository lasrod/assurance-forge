//! af-mcp: launched by the user's agent, with the folders the user allows
//! it (`--allow <folder>`, once or more). It speaks MCP on stdin and
//! stdout; its log is on stderr.

use std::path::PathBuf;
use std::process::ExitCode;

use af_mcp::{Mcp, Server};
use rmcp::ServiceExt as _;

const USAGE: &str = "usage: af-mcp [--allow <folder>]...\n\
Serves Assurance Forge to your MCP client over stdio. It opens case files \
only inside the folders allowed, read-only, and writes a review report only \
beside the case.";

fn main() -> ExitCode {
    let mut folders = Vec::new();
    let mut arguments = std::env::args_os().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--allow") => match arguments.next() {
                Some(folder) => folders.push(PathBuf::from(folder)),
                None => return usage(),
            },
            Some("--version") => {
                println!("af-mcp {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            Some("--help") => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            _ => return usage(),
        }
    }
    // This process, told apart from another and from a restart (MF13).
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let instance = format!("{started:x}{:x}", std::process::id());
    let server = Server::new(&folders, &instance).with_instances(af_link::instances());
    if server.allowed_folders() < folders.len() {
        eprintln!(
            "af-mcp: {} of {} allowed folders are not folders",
            folders.len() - server.allowed_folders(),
            folders.len()
        );
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("af-mcp: {error}");
            return ExitCode::FAILURE;
        }
    };
    let served = runtime.block_on(async {
        let running = Mcp::new(server).serve(rmcp::transport::stdio()).await?;
        running.waiting().await?;
        Ok::<(), Box<dyn std::error::Error>>(())
    });
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("af-mcp: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
