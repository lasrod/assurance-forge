//! For the tests of this crate, af-mcp and af-link that need what a computer
//! may not let them make, such as a symbolic link (#1668).

/// Whether a test could make what it needs. Where it could not, that part of
/// the test is left out, and said to be; in CI, whose results the security
/// case cites, it fails instead, so that a test passed there tried it all.
#[track_caller]
pub fn tried(made: bool, what: &str) -> bool {
    tried_where(std::env::var_os("CI").is_some(), made, what)
}

#[track_caller]
fn tried_where(in_ci: bool, made: bool, what: &str) -> bool {
    if !made {
        assert!(
            !in_ci,
            "{what} could not be made: in CI no part of a test is left out"
        );
        eprintln!("{what} could not be made here: that part is skipped");
    }
    made
}

#[test]
fn a_part_that_cannot_be_tried_is_left_out_here_and_fails_in_ci() {
    assert!(tried_where(true, true, "a link"));
    assert!(tried_where(false, true, "a link"));
    assert!(!tried_where(false, false, "a link"));
    assert!(std::panic::catch_unwind(|| tried_where(true, false, "a link")).is_err());
}
