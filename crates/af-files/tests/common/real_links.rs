//! For the tests that make a link to another computer on this one's disk.

/// Whether `test` may make its links, to addresses kept for documentation:
/// in CI alone, whose results the security case cites. On a person's computer
/// a link followed by mistake would ask a network that may be somebody else's
/// for them, so the test is left out there, and said to be; one beside it
/// tries the same with a stand-in for the disk.
pub fn made_here(test: &str) -> bool {
    let made = std::env::var_os("CI").is_some();
    if !made {
        eprintln!(
            "{test}: left out, as it makes links to another computer, which is done in CI alone"
        );
    }
    made
}
