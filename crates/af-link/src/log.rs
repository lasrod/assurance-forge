//! The security event log's form (SD13), one for both ends of the link:
//! the desktop's log file (`af_desktop::security_log`) and af-mcp's
//! standard error (MF12) write each event as one line of JSON, its UTC
//! time, a code of [`codes`], the client and the session first, then what
//! the event names. Never a case's text, a token or a pairing code: each
//! shell's entry has no field for one.
//!
//! The time is given by the shell that writes the line: it is the
//! operating system's clock, which a pure crate does not read.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// The longest a name in a line is kept: a client's, a session's, a tool's,
/// a command's, an origin's; and a panic's place and message.
pub const NAME_MAX: usize = 256;

/// What each line says happened. AF-SEC-001 to 016 and 030 are the
/// desktop's log file's; 016 is af-mcp's too, and 017 to 029 af-mcp's own,
/// on its standard error.
pub mod codes {
    /// Agents (MCP) turned on: the link listens.
    pub const AGENTS_ON: &str = "AF-SEC-001";
    /// Agents (MCP) turned off: the link stops.
    pub const AGENTS_OFF: &str = "AF-SEC-002";
    /// A connection to the link greeted with its token: let in. Each one
    /// is logged (SD13, changed on 14 December 2026).
    pub const LINK_ACCEPTED: &str = "AF-SEC-003";
    /// A connection greeted with another token, or with no greeting.
    pub const LINK_WRONG_TOKEN: &str = "AF-SEC-004";
    /// A connection refused: as many were open as the link keeps.
    pub const LINK_TOO_MANY: &str = "AF-SEC-005";
    /// A connection closed: it sent no greeting in time.
    pub const LINK_NO_GREETING: &str = "AF-SEC-006";
    /// The user let a client read or file.
    pub const GRANT_GIVEN: &str = "AF-SEC-007";
    /// The user refused a client (**Not now**).
    pub const GRANT_REFUSED: &str = "AF-SEC-008";
    /// A client filed in the review: a finding, a mark, a word on a
    /// finding, or a proposal.
    pub const FILING_ALLOWED: &str = "AF-SEC-009";
    /// A client's filing was refused, with the refusal's code.
    pub const FILING_REFUSED: &str = "AF-SEC-010";
    /// The user stopped sharing their pattern library with a client
    /// (TP15, #900).
    pub const LIBRARY_WITHDRAWN: &str = "AF-SEC-011";
    /// A client's `save` (or `save_review`) wrote the case, its review or
    /// both (`wrote`) to the user's files, with the refusal that stopped
    /// the rest if one did (SG6 of the agent save plan).
    pub const SAVE_ALLOWED: &str = "AF-SEC-012";
    /// A client's `save` was refused before it wrote anything, with the
    /// refusal's code.
    pub const SAVE_REFUSED: &str = "AF-SEC-013";
    /// A client's `cited_file` was answered: the application gave af-mcp
    /// the location of a file the case cites, which af-mcp reads inside its
    /// allowed folders (#1025). Never the location.
    pub const CITED_GIVEN: &str = "AF-SEC-014";
    /// A client's `cited_file` was refused by the application, with the
    /// refusal's code.
    pub const CITED_REFUSED: &str = "AF-SEC-015";
    /// A command of the page, or a client's call over the link or to
    /// af-mcp, panicked: refused, and the application or af-mcp went on
    /// (ASVS V16.3.4, #920). With the command or the tool, where in the
    /// source the panic began, and its message when it is fixed text
    /// (`crate::panics`).
    pub const PANICKED: &str = "AF-SEC-016";
    /// af-mcp answered a client's call: its tool and how long it took.
    pub const CALL_ANSWERED: &str = "AF-SEC-017";
    /// af-mcp refused a client's call, with the refusal's code: an
    /// argument refused (AF-MCP-011), a path outside the allowed folders
    /// (AF-MCP-002), a stale state (AF-MCP-006), a grant not given, and
    /// every other.
    pub const CALL_REFUSED: &str = "AF-SEC-018";
    /// The web link listens, on its port (WL4).
    pub const WEB_LISTENING: &str = "AF-SEC-019";
    /// A page proved the pairing code and was let in (WL5): the web link's
    /// authentication, succeeded.
    pub const WEB_PAIRED: &str = "AF-SEC-020";
    /// A connection to the web link refused with 403 before its WebSocket
    /// opened: its `Origin`, `Host` or path not allowed (WL3). With the
    /// `Origin` it sent.
    pub const WEB_FORBIDDEN: &str = "AF-SEC-021";
    /// A page refused at its pairing, with the refusal's code: no code
    /// given or the code expired (AF-MCP-020), a wrong proof or none
    /// (AF-MCP-021), another page paired (AF-MCP-022).
    pub const WEB_PAGE_REFUSED: &str = "AF-SEC-022";
    /// A connection to the web link closed: no WebSocket's opening, or no
    /// greeting, in time or in its form.
    pub const WEB_NO_GREETING: &str = "AF-SEC-023";
    /// The pairing code dropped after its wrong proofs (WL5).
    pub const WEB_CODE_DROPPED: &str = "AF-SEC-024";
    /// The paired page gone: closed, or silent too long (WL8).
    pub const WEB_PAGE_GONE: &str = "AF-SEC-025";
    /// The paired page let go: the agent gave another code (WL5).
    pub const WEB_PAGE_LET_GO: &str = "AF-SEC-026";
    /// A connection to the web link closed unread: as many were in their
    /// handshake as it takes at once (WL12).
    pub const WEB_TOO_MANY: &str = "AF-SEC-027";
    /// Of the folders af-mcp was allowed, some are not folders and were
    /// left out (`left_out` of `allowed`).
    pub const FOLDERS_LEFT_OUT: &str = "AF-SEC-028";
    /// af-mcp ended on an error: the protocol's, or its runtime's.
    pub const ENDED: &str = "AF-SEC-029";
    /// The user withdrew **Always for this client** from a client (#1280):
    /// it is asked again at its next filing.
    pub const ALWAYS_WITHDRAWN: &str = "AF-SEC-030";
}

/// `name` cut to [`NAME_MAX`] bytes, at a character's end: a client
/// names itself, and a name of megabytes would break a log's cap.
#[must_use]
pub fn short(name: Option<String>) -> Option<String> {
    name.map(|mut name| {
        if name.len() > NAME_MAX {
            let mut end = NAME_MAX;
            while !name.is_char_boundary(end) {
                end -= 1;
            }
            name.truncate(end);
        }
        name
    })
}

/// `entry` as one line of the log, without its line end: JSON, with every
/// control character and every character that moves or breaks text as a
/// reader shows it (a line or paragraph separator, a direction mark or
/// override) written as an escape, so that a client's name or an origin can
/// neither start a line nor make one read as another (ASVS V16.4.1). The
/// line reads back as the same JSON. `None` if `entry` is not JSON.
#[must_use]
pub fn line(entry: &impl Serialize) -> Option<String> {
    let text = serde_json::to_string(entry).ok()?;
    // Outside a string JSON has only ASCII that is no control character,
    // so each character escaped here was in a string, where an escape
    // reads back as the character.
    let mut line = String::with_capacity(text.len());
    for each in text.chars() {
        if escaped(each) {
            let mut units = [0; 2];
            for unit in each.encode_utf16(&mut units) {
                line.push_str(&format!("\\u{unit:04x}"));
            }
        } else {
            line.push(each);
        }
    }
    Some(line)
}

/// Whether `each` is written as an escape in a line.
fn escaped(each: char) -> bool {
    each.is_control()
        || matches!(
            each,
            '\u{061c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
                | '\u{feff}'
        )
}

/// `time` in UTC, to the second, as ISO 8601: `2026-12-08T21:04:05Z`.
#[must_use]
pub fn utc(time: SystemTime) -> String {
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0);
    let of_day = seconds % 86_400;
    // Howard Hinnant's days-to-civil: the proleptic Gregorian calendar.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn times_are_utc_to_the_second() {
        assert_eq!(utc(at(0)), "1970-01-01T00:00:00Z");
        // 2000-02-29, a leap day of a year divisible by 400.
        assert_eq!(utc(at(951_782_400)), "2000-02-29T00:00:00Z");
        assert_eq!(utc(at(1_796_763_845)), "2026-12-08T21:04:05Z");
        assert_eq!(utc(at(1_798_761_599)), "2026-12-31T23:59:59Z");
        assert_eq!(utc(at(1_798_761_600)), "2027-01-01T00:00:00Z");
    }

    #[test]
    fn a_name_is_kept_to_its_cap_at_a_characters_end() {
        assert_eq!(NAME_MAX, 256);
        let long = format!("a{}", "é".repeat(200));
        let kept = short(Some(long)).unwrap_or_default();
        assert_eq!(kept.len(), NAME_MAX - 1);
        assert!(kept.ends_with('é'));
        assert_eq!(short(Some("codex".to_owned())).as_deref(), Some("codex"));
    }

    #[test]
    fn a_line_is_one_line_of_json_that_reads_back_as_written() {
        // V16.4.1: a name that holds a line end, a carriage return, an
        // escape sequence, a C1 control, a line separator or a direction
        // override is one line, with none of them in it as itself.
        let name = "nope\n{\"code\":\"AF-SEC-017\"}\r\u{1b}[2K\u{7}\u{0}\u{7f}\u{85}\u{2028}\u{202e}\u{2067}é\u{1d11e}";
        let entry =
            serde_json::json!({ "time": "t", "code": codes::CALL_ANSWERED, "client": name });
        let line = line(&entry).unwrap_or_default();
        assert!(
            !line
                .chars()
                .any(|each| each.is_control()
                    || matches!(each, '\u{2028}' | '\u{202e}' | '\u{2067}')),
            "{line:?}"
        );
        assert!(
            line.contains("\\u007f\\u0085\\u2028\\u202e\\u2067é\u{1d11e}"),
            "{line}"
        );
        let read: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
        assert_eq!(read, entry);
    }
}
