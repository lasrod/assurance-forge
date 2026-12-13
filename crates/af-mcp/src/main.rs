//! af-mcp: launched by the user's agent, with the folders the user allows
//! it (`--allow <folder>`, once or more). It speaks MCP on stdin and
//! stdout; its log is on stderr.

use std::path::PathBuf;
use std::process::ExitCode;

use af_mcp::{Mcp, Server};
use rmcp::ServiceExt as _;

const USAGE: &str = "usage: af-mcp [--allow <folder>]... [--web-port <port>] [--web-origin <origin>]... \
[--challenges whenAsked|whileBuilding|never]\n\
Serves Assurance Forge to your MCP client over stdio. It opens case files \
only inside the folders allowed, read-only, and writes a review report only \
beside the case. Paired with Assurance Forge in a browser (the tool pair), \
it listens for that page on 127.0.0.1, on port 47613 unless --web-port says \
another; --web-origin lets in a page of another origin than the built-in ones. \
--challenges says when an agent may challenge a case file: whenAsked, the \
default, takes no challenge on a file, where nothing is asked; in Assurance \
Forge its own setting says.";

fn main() -> ExitCode {
    let mut folders = Vec::new();
    let mut web_port = af_mcp::web::DEFAULT_PORT;
    let mut web_origins = Vec::new();
    let mut challenges = af_agent::ChallengeSetting::default();
    let mut arguments = std::env::args_os().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--allow") => match arguments.next() {
                Some(folder) => folders.push(PathBuf::from(folder)),
                None => return usage(),
            },
            Some("--web-port") => match arguments
                .next()
                .and_then(|port| port.to_str()?.parse().ok())
            {
                Some(port) => web_port = port,
                None => return usage(),
            },
            Some("--web-origin") => match arguments
                .next()
                .and_then(|origin| origin.into_string().ok())
            {
                Some(origin) => web_origins.push(origin),
                None => return usage(),
            },
            Some("--challenges") => match arguments
                .next()
                .and_then(|word| af_agent::ChallengeSetting::from_word(word.to_str()?))
            {
                Some(setting) => challenges = setting,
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
    // A panic outside a tool call's catch, written as a line of the log
    // with no case's text in it (V16.3.4, #920).
    af_link::panics::set_uncaught(|caught| {
        eprintln!("{}", af_mcp::panic_line(caught));
        true
    });
    // This process, told apart from another and from a restart (MF13).
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let instance = format!("{started:x}{:x}", std::process::id());
    let server = Server::new(&folders, &instance)
        .with_instances(af_link::instances())
        .with_web(web_port, &web_origins)
        .with_challenges(challenges);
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
        // The protocol's error can quote what the client sent: escaped, and
        // cut so that it cannot fill the log.
        Err(error) => {
            eprintln!(
                "af-mcp: {}",
                af_mcp::logged_within(&error.to_string(), af_mcp::LOGGED_ERROR_CHARACTERS)
            );
            ExitCode::FAILURE
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}
