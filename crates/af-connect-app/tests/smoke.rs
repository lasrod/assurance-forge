//! The program starts with its window and says where it finds af-mcp.

#[cfg(windows)]
#[test]
fn it_starts_with_its_window() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_af-connect-app"))
        .arg("--smoke")
        .output()
        .unwrap_or_else(|error| panic!("af-connect-app did not start: {error}"));
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(log.contains("af-connect-app smoke window=true"), "{log}");
    assert!(
        log.lines().any(
            |line| line.starts_with("af-connect-app smoke agents found=")
                && line.contains(" plugin=false temporary=none path=")
        ),
        "{log}"
    );
    assert_eq!(output.status.code(), Some(0), "{log}");
}
