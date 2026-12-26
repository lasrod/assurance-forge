//! The program: its arguments, and MCP on stdin and stdout; its log is on
//! stderr, a line of JSON for each event ([`crate::log`]).

use std::path::PathBuf;
use std::process::ExitCode;

use crate::log::{self, Line, codes};
use crate::{Build, Mcp, Server};
use rmcp::ServiceExt as _;

const USAGE: &str = "[--allow <folder>]... [--web-port <port>] [--web-origin <origin>]... \
[--challenges whenAsked|whileBuilding|never]\n\
Serves Assurance Forge to your MCP client over stdio. It opens case files \
only inside the folders allowed, read-only, and writes a review report only \
beside the case. Paired with Assurance Forge in a browser (the tool pair), \
it listens for that page on 127.0.0.1, on port 47613 unless --web-port says \
another; --web-origin lets in a page of another origin than the built-in ones. \
--challenges says when an agent may challenge a case file: whenAsked, the \
default, takes no challenge on a file, where nothing is asked; in Assurance \
Forge its own setting says.";

/// Serves `build` over stdio as the program's arguments say, until its client
/// leaves.
pub fn run(build: Build) -> ExitCode {
    let mut folders = Vec::new();
    let mut web_port = crate::web::DEFAULT_PORT;
    let mut web_origins = Vec::new();
    let mut challenges = af_agent::ChallengeSetting::default();
    let mut arguments = std::env::args_os().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--allow") => match arguments.next() {
                Some(folder) => folders.push(PathBuf::from(folder)),
                None => return usage(&build),
            },
            Some("--web-port") => match arguments
                .next()
                .and_then(|port| port.to_str()?.parse().ok())
            {
                Some(port) => web_port = port,
                None => return usage(&build),
            },
            Some("--web-origin") => match arguments
                .next()
                .and_then(|origin| origin.into_string().ok())
            {
                Some(origin) => web_origins.push(origin),
                None => return usage(&build),
            },
            Some("--challenges") => match arguments
                .next()
                .and_then(|word| af_agent::ChallengeSetting::from_word(word.to_str()?))
            {
                Some(setting) => challenges = setting,
                None => return usage(&build),
            },
            Some("--version") => {
                println!("{} {}", build.name, build.version);
                return ExitCode::SUCCESS;
            }
            Some("--help") => {
                println!("usage: {} {USAGE}", build.name);
                return ExitCode::SUCCESS;
            }
            _ => return usage(&build),
        }
    }
    // This process, told apart from another and from a restart (MF13):
    // the session its log lines name.
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    let instance = format!("{started:x}{:x}", std::process::id());
    // A panic outside a tool call's catch, written as a line of the log
    // with no case's text in it (V16.3.4, #920).
    let session = instance.clone();
    af_link::panics::set_uncaught(move |caught| {
        crate::panic_line(caught).in_session(&session).write();
        true
    });
    let server = Server::new(&folders, &instance)
        .with_instances(af_link::instances())
        .with_web(web_port, &web_origins)
        .with_challenges(challenges);
    if server.allowed_folders() < folders.len() {
        Line {
            allowed: Some(folders.len()),
            left_out: Some(folders.len() - server.allowed_folders()),
            ..Line::new(codes::FOLDERS_LEFT_OUT).in_session(&instance)
        }
        .write();
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            ended(&error.to_string(), &instance);
            return ExitCode::FAILURE;
        }
    };
    let served = runtime.block_on(async {
        let running = Mcp::new(server)
            .of_build(build)
            .serve(rmcp::transport::stdio())
            .await?;
        running.waiting().await?;
        Ok::<(), Box<dyn std::error::Error>>(())
    });
    match served {
        Ok(()) => ExitCode::SUCCESS,
        // The protocol's error can quote what the client sent: escaped, and
        // cut so that it cannot fill the log.
        Err(error) => {
            ended(&error.to_string(), &instance);
            ExitCode::FAILURE
        }
    }
}

/// Logs that af-mcp ended on `error`, cut so that it cannot fill the log.
fn ended(error: &str, session: &str) {
    Line {
        error: Some(log::cut(error, log::ERROR_CHARACTERS)),
        ..Line::new(codes::ENDED).in_session(session)
    }
    .write();
}

fn usage(build: &Build) -> ExitCode {
    eprintln!("usage: {} {USAGE}", build.name);
    ExitCode::from(2)
}
