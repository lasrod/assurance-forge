//! The project's own code opens no connection (RA1, #1225): what would dial
//! or send is found nowhere in the crates' sources. `af-mcp` listens on the
//! loopback address for the web page to dial (WL4), which is not a
//! connection of its own. An HTTP client added as a dependency is refused by
//! deny.toml's `[bans]`, and what the desktop's webview does by itself is
//! measured by `crates/af-desktop/packaging/network-check.mjs`.

use std::path::{Path, PathBuf};

/// What opens a connection, sends a datagram or looks a host up.
const DIALS: [&str; 9] = [
    "TcpStream::connect",
    "UdpSocket",
    "ToSocketAddrs",
    "to_socket_addrs",
    "tokio::net",
    "reqwest",
    "tungstenite::connect",
    "tungstenite::client",
    "socket2",
];

fn sources(folder: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            into.push(path);
        }
    }
}

/// The lines of `text` that dial, but for comments and the file's own test
/// module, which is its last item when it is written in it. One in a file of
/// its own (`mod tests;`) ends nothing here.
fn dialling(text: &str) -> Vec<(usize, &str)> {
    let text = text.split("#[cfg(test)]\nmod tests {").next().unwrap_or("");
    text.lines()
        .enumerate()
        .map(|(number, line)| (number + 1, line.trim()))
        .filter(|(_, line)| !line.starts_with("//"))
        .filter(|(_, line)| DIALS.iter().any(|dial| line.contains(dial)))
        .collect()
}

#[test]
fn no_crate_of_the_project_opens_a_connection() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut read = 0;
    let mut found = Vec::new();
    for folder in std::fs::read_dir(&crates).into_iter().flatten().flatten() {
        let mut files = Vec::new();
        sources(&folder.path().join("src"), &mut files);
        files.extend(Some(folder.path().join("build.rs")).filter(|file| file.exists()));
        for file in files {
            let text = std::fs::read_to_string(&file)
                .unwrap_or_else(|error| panic!("{} is not read: {error}", file.display()));
            // A checkout on Windows may hold the sources with CRLF.
            let text = text.replace("\r\n", "\n");
            read += 1;
            for (number, line) in dialling(&text) {
                found.push(format!("{}:{number}: {line}", file.display()));
            }
        }
    }
    assert!(read > 50, "setup: only {read} sources read");
    assert!(
        found.is_empty(),
        "the project's own code opens no connection (RA1, #1225):\n{}",
        found.join("\n")
    );
}

#[test]
fn a_line_that_dials_is_found_and_a_comment_or_a_test_is_not() {
    let text = "//! UdpSocket\nlet a = TcpStream::connect(to);\n// reqwest\n#[cfg(test)]\nmod tests {\nUdpSocket\n}";
    assert_eq!(
        dialling(text),
        [(2, "let a = TcpStream::connect(to);")],
        "only the code's own line"
    );
    // The tests in a file of their own: what follows their name is code.
    let text = "#[cfg(test)]\nmod tests;\nlet a = TcpStream::connect(to);";
    assert_eq!(dialling(text), [(3, "let a = TcpStream::connect(to);")]);
}
