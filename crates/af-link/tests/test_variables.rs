//! TM3: a test-only switch acts only in the build for the tests. The
//! shells (af-desktop, af-mcp, af-link) read a variable kept for the tests
//! only through `af_link::test_variable`, which a release build compiles to
//! `None`; any other read of the environment in their sources, outside
//! their tests, is one of the platform's, named below with why (#920).

/// What reads the process's environment.
const READS: [&str; 4] = ["env::var(", "env::var_os(", "env::vars(", "env::vars_os("];

/// The shells, whose release builds are shipped.
const SHELLS: [&str; 3] = ["af-desktop", "af-mcp", "af-link"];

/// The reads of the environment a release build may make: the platform's,
/// each with why. A line is matched as it is written, trimmed.
const PLATFORM: [(&str, &str); 4] = [
    (
        r#"let file = std::env::var_os("APPIMAGE").map(PathBuf::from);"#,
        "af-desktop: the AppImage's own path, set by the AppImage runtime, to tell an installed copy",
    ),
    (
        r#"let mount = std::env::var_os("APPDIR").map(PathBuf::from);"#,
        "af-desktop: where the AppImage runtime mounted it",
    ),
    (
        r#"let system = std::env::var_os("SystemRoot")"#,
        "af-link: the Windows folder, so icacls.exe is the system's own",
    ),
    (
        "let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());",
        "af-link: the platform's folders for the instance records (LOCALAPPDATA, HOME, XDG_RUNTIME_DIR)",
    ),
];

/// The one read of a variable kept for the tests, inside
/// `af_link::test_variable`.
const TEST_READ: &str = "std::env::var(name).ok().filter(|value| !value.is_empty())";

/// Each `.rs` file under `folder`.
fn sources(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// A shell's code, outside its tests: a file's test module is its last
/// item.
fn code(text: &str) -> &str {
    text.split("#[cfg(test)]\nmod tests")
        .next()
        .unwrap_or_default()
}

#[test]
fn the_release_build_reads_no_test_variable() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut unexplained = Vec::new();
    let mut test_reads = 0;
    let mut read = 0;
    for shell in SHELLS {
        let mut files = Vec::new();
        sources(&crates.join(shell).join("src"), &mut files);
        assert!(!files.is_empty(), "{shell}: no sources found");
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            read += 1;
            for (number, line) in code(&text).lines().enumerate() {
                let line = line.trim();
                if line.starts_with("//") {
                    continue;
                }
                let place = format!("{}:{}: {line}", file.display(), number + 1);
                if line == TEST_READ {
                    test_reads += 1;
                    continue;
                }
                if READS.iter().any(|reads| line.contains(reads))
                    && !PLATFORM.iter().any(|(allowed, _)| line == *allowed)
                {
                    unexplained.push(place);
                } else if line.contains("_VARIABLE")
                    && !line.starts_with("pub const ")
                    && !line.contains("test_variable(")
                {
                    // A variable kept for the tests is read through
                    // test_variable alone.
                    unexplained.push(place);
                }
            }
        }
    }
    assert!(read > 3, "the shells' sources were read");
    assert!(
        unexplained.is_empty(),
        "an environment read outside af_link::test_variable and the platform's (TM3):\n{}",
        unexplained.join("\n")
    );
    assert_eq!(test_reads, 1, "af_link::test_variable's one read");
    // That read is compiled only into a build for the tests; a release build
    // has the one that reads nothing.
    let link = std::fs::read_to_string(crates.join("af-link/src/lib.rs")).unwrap_or_default();
    let link = code(&link);
    assert!(
        link.contains(&format!(
            "#[cfg(debug_assertions)]\npub fn test_variable(name: &str) -> Option<String> {{\n    {TEST_READ}\n}}"
        )),
        "test_variable reads only in a debug build"
    );
    assert!(
        link.contains(
            "#[cfg(not(debug_assertions))]\npub fn test_variable(_name: &str) -> Option<String> {\n    None\n}"
        ),
        "a release build's test_variable reads nothing"
    );
}

/// `test_variable` reads a variable that is set (`PATH` always is) in a
/// build for the tests, and nothing in a release build
/// (`cargo test --release -p af-link --test test_variables`).
#[test]
fn test_variable_reads_only_in_a_build_for_the_tests() {
    let read = af_link::test_variable("PATH");
    if cfg!(debug_assertions) {
        assert!(read.is_some(), "a debug build reads it");
    } else {
        assert_eq!(read, None, "a release build reads nothing");
    }
}
