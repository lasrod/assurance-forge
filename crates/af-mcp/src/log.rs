//! af-mcp's log, on its standard error (MF12; SD13, changed on 14 December
//! 2026): one line of JSON for each event, in the security event log's form
//! (`af_link::log`), which the desktop's log file has too: its UTC time,
//! a code, the client by its MCP name and af-mcp's session, then what the
//! event names. A call answered or refused, with the refusal's code (an
//! argument refused, a path outside the allowed folders, a stale state);
//! the web link's listening, each pairing and each refusal; a panic.
//!
//! Never a case's text, a token or a pairing code: a line has no field for
//! one, and a client's text (an unknown tool's name, the protocol's error)
//! is cut, and written escaped by [`af_link::log::line`].

use std::time::SystemTime;

use af_link::log::short;
use serde::Serialize;

pub use af_link::log::codes;

/// One line of af-mcp's log.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Line {
    /// UTC, to the second: `2026-12-14T21:04:05Z`, stamped when written.
    pub time: String,
    pub code: String,
    /// The client, by the name it gave in its MCP handshake.
    pub client: Option<String>,
    /// af-mcp's session: the instance the desktop's log names it by too.
    pub session: Option<String>,
    /// A call's tool; an unknown one's name cut to [`TOOL_CHARACTERS`]
    /// by the caller, at most 259 bytes with its `...`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// A refusal, by its code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    /// How long a call took, in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
    /// Where in the source a panic began: file, line and column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// A panic's message, when Rust hands it over as fixed text
    /// (`af_link::panics`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panic: Option<String>,
    /// The web link's port.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// The page connected to the web link, by its number in this process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    /// The `Origin` a connection refused by the web link sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// How many folders af-mcp was allowed, and how many of them it left
    /// out as not folders.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<usize>,
    /// The error af-mcp ended on, cut to [`ERROR_CHARACTERS`]: the
    /// protocol's may quote what the client sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// How many characters of a client's tool name a line keeps.
pub const TOOL_CHARACTERS: usize = 64;

/// How many characters of the error af-mcp ended on a line keeps.
pub const ERROR_CHARACTERS: usize = 1024;

impl Line {
    /// An event of `code`.
    #[must_use]
    pub fn new(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            ..Self::default()
        }
    }

    /// This event in af-mcp's session `session`.
    #[must_use]
    pub fn in_session(mut self, session: &str) -> Self {
        self.session = Some(session.to_owned());
        self
    }

    /// The line, stamped `now`: one line of JSON, without its end.
    #[must_use]
    pub fn text_at(mut self, now: SystemTime) -> String {
        self.time = af_link::log::utc(now);
        self.client = short(self.client);
        self.session = short(self.session);
        // A tool's name is cut by its caller ([`cut`], to
        // [`TOOL_CHARACTERS`]), so that its `...` is kept.
        self.at = short(self.at);
        self.panic = short(self.panic);
        self.origin = short(self.origin);
        af_link::log::line(&self).unwrap_or_default()
    }

    /// Writes the line to af-mcp's standard error, stamped now.
    pub fn write(self) {
        eprintln!("{}", self.text_at(SystemTime::now()));
    }
}

/// `text`, a client's, cut to `characters`, with `...` when it was cut,
/// so that it cannot fill the log; [`af_link::log::line`] escapes it.
#[must_use]
pub fn cut(text: &str, characters: usize) -> String {
    let mut kept: String = text.chars().take(characters).collect();
    if kept.len() < text.len() {
        kept.push_str("...");
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn a_line_has_the_security_logs_form_with_a_utc_time() {
        // SD13, changed on 14 December 2026: time, code, client and session
        // first, as the desktop's log file has them, then the event's own
        // fields, none written when not given.
        let line = Line {
            client: Some("claude-code".to_owned()),
            tool: Some("open_case".to_owned()),
            refusal: Some("AF-MCP-002".to_owned()),
            ms: Some(3),
            ..Line::new(codes::CALL_REFUSED).in_session("19b2c")
        }
        .text_at(UNIX_EPOCH + Duration::from_secs(1_796_763_845));
        assert_eq!(
            line,
            r#"{"time":"2026-12-08T21:04:05Z","code":"AF-SEC-018","client":"claude-code","session":"19b2c","tool":"open_case","refusal":"AF-MCP-002","ms":3}"#
        );
        let bare = Line::new(codes::WEB_TOO_MANY).text_at(UNIX_EPOCH);
        assert_eq!(
            bare,
            r#"{"time":"1970-01-01T00:00:00Z","code":"AF-SEC-027","client":null,"session":null}"#
        );
    }

    #[test]
    fn a_clients_text_is_cut_and_written_on_one_line() {
        // #921, V16.4.1: one line, whatever the client sent.
        assert_eq!(cut(&"x".repeat(64), 64), "x".repeat(64));
        assert_eq!(cut(&"x".repeat(65), 64), format!("{}...", "x".repeat(64)));
        // A name of wide characters keeps its mark of the cut.
        let wide = Line {
            tool: Some(cut(&"\u{1f600}".repeat(65), TOOL_CHARACTERS)),
            ..Line::new(codes::CALL_REFUSED)
        }
        .text_at(UNIX_EPOCH);
        assert!(
            wide.contains(r#"..."}"#) || wide.contains(r#"...","#),
            "{wide}"
        );
        let line = Line {
            error: Some(cut(&"\n".repeat(10_000), ERROR_CHARACTERS)),
            ..Line::new(codes::ENDED)
        }
        .text_at(UNIX_EPOCH);
        assert_eq!(line.lines().count(), 1);
        assert!(line.contains(r#""error":"\n\n"#), "{line}");
        assert!(line.len() < 2 * ERROR_CHARACTERS + 200, "{}", line.len());
    }
}
