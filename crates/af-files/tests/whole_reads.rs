//! SD14: wherever af-desktop, af-mcp or af-link reads a file whole, it reads
//! it through this crate, at most to a cap and one byte, its length first
//! (`read_capped`, `read_here`). A read of a whole file written in their
//! sources any other way is found here, outside their tests.

/// What reads a file or a stream to its end, with no cap.
const UNCAPPED: [&str; 5] = [
    "fs::read(",
    "read_to_string(",
    "read_to_end(",
    "from_reader(",
    "io::copy(",
];

/// The shells that read files whole.
const SHELLS: [&str; 3] = ["af-desktop", "af-mcp", "af-link"];

/// Each `.rs` file under `folder`, but for a crate's test module in files of
/// its own (`tests.rs` and `tests/`).
fn sources(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.file_stem().is_some_and(|stem| stem == "tests") {
            continue;
        }
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn the_shells_read_no_file_whole_but_through_a_cap() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut uncapped = Vec::new();
    let mut read = 0;
    for shell in SHELLS {
        let mut files = Vec::new();
        sources(&crates.join(shell).join("src"), &mut files);
        assert!(!files.is_empty(), "{shell}: no sources found");
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            read += 1;
            // A crate's tests are its own: they read what they wrote. A
            // test module written in the file is its last item; one in a
            // file of its own ends nothing here.
            let code = text
                .split("#[cfg(test)]\nmod tests {")
                .next()
                .unwrap_or_default();
            for (number, line) in code.lines().enumerate() {
                let line = line.trim_start();
                if line.starts_with("//") {
                    continue;
                }
                if UNCAPPED.iter().any(|read| line.contains(read)) {
                    uncapped.push(format!("{}:{}: {line}", file.display(), number + 1));
                }
            }
        }
    }
    assert!(read > 3, "the shells' sources were read");
    assert!(
        uncapped.is_empty(),
        "read whole with no cap (use af_files::read_capped):\n{}",
        uncapped.join("\n")
    );
}
