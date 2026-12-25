//! TM3: a test-only switch acts only in the build for the tests. The
//! shells (af-desktop, af-mcp, af-link) read a variable kept for the tests
//! only through `af_link::test_variable`, which a shipped build (release,
//! without the `test-variables` feature) compiles to `None`; any other read
//! of the environment in their sources, outside their tests, is one of the
//! platform's, named below with why (#920).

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
const TEST_READ: &str = "std::env::var_os(name).filter(|value| !value.is_empty())";

/// The build for the tests: a debug build, or one with the feature.
const FOR_TESTS: &str = r#"any(debug_assertions, feature = "test-variables")"#;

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

/// A shell's code, outside its tests: a test module written in the file is
/// its last item. One in a file of its own (`mod tests;`) ends nothing here.
fn code(text: &str) -> &str {
    text.split("#[cfg(test)]\nmod tests {")
        .next()
        .unwrap_or_default()
}

#[test]
fn what_follows_the_name_of_a_test_module_in_its_own_file_is_code() {
    assert_eq!(code("a\n#[cfg(test)]\nmod tests {\nb\n}"), "a\n");
    let own_file = "a\n#[cfg(test)]\nmod tests;\nb";
    assert_eq!(code(own_file), own_file);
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
                if line.starts_with("use std::env::") || line.starts_with("use ::std::env::") {
                    // `var` or `var_os` imported would be called bare,
                    // unseen by READS.
                    unexplained.push(place);
                } else if READS.iter().any(|reads| line.contains(reads))
                    && !PLATFORM.iter().any(|(allowed, _)| line == *allowed)
                {
                    unexplained.push(place);
                } else if line.contains("_VARIABLE")
                    && !line.starts_with("pub const ")
                    && !line.contains("test_variable(")
                    && !line.contains("test_seconds(")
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
    // That read is compiled only into a build for the tests; a shipped build
    // has the one that reads nothing.
    let link = std::fs::read_to_string(crates.join("af-link/src/lib.rs")).unwrap_or_default();
    let link = code(&link);
    let reads = format!(
        "#[cfg({FOR_TESTS})]\npub fn test_variable(name: &str) -> Option<std::ffi::OsString> {{\n    {TEST_READ}\n}}"
    );
    assert!(
        link.contains(&reads),
        "test_variable reads only in a build for the tests"
    );
    let reads_nothing = format!(
        "#[cfg(not({FOR_TESTS}))]\npub fn test_variable(_name: &str) -> Option<std::ffi::OsString> {{\n    None\n}}"
    );
    assert!(
        link.contains(&reads_nothing),
        "a shipped build's test_variable reads nothing"
    );
    // The feature is the tests' alone: nothing turns it on by default, and
    // the packages are built without it.
    let desktop = std::fs::read_to_string(crates.join("af-desktop/Cargo.toml")).unwrap_or_default();
    assert!(
        desktop.contains(r#"test-variables = ["af-link/test-variables"]"#),
        "af-desktop forwards the feature"
    );
    for manifest in [
        "af-desktop/Cargo.toml",
        "af-mcp/Cargo.toml",
        "af-link/Cargo.toml",
    ] {
        let text = std::fs::read_to_string(crates.join(manifest)).unwrap_or_default();
        assert!(
            !text.contains("default ="),
            "{manifest}: no default features"
        );
        let depends = text
            .lines()
            .filter(|line| line.starts_with("af-link ="))
            .all(|line| !line.contains("test-variables"));
        assert!(depends, "{manifest}: af-link without the feature");
    }
    let package =
        std::fs::read_to_string(crates.join("../ui/scripts/package.mjs")).unwrap_or_default();
    assert!(
        !package.is_empty() && !package.contains("test-variables"),
        "the packages are built without the feature"
    );
}

/// `test_variable` reads a variable that is set (`PATH` always is) in a
/// build for the tests, and nothing in a shipped build
/// (`cargo test --release -p af-link --test test_variables`).
#[test]
fn test_variable_reads_only_in_a_build_for_the_tests() {
    let read = af_link::test_variable("PATH");
    if cfg!(any(debug_assertions, feature = "test-variables")) {
        assert!(read.is_some(), "a build for the tests reads it");
    } else {
        assert_eq!(read, None, "a shipped build reads nothing");
    }
}
