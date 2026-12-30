//! What af-mcp and an application say to each other over a link: a tool
//! call and its reply (milestone 5, steps 2 and 3; DL2 and WL3 in
//! `ARCHITECTURE.md`). The desktop's pipe or socket (`af-link`) and the web
//! page's WebSocket carry the same two messages, one JSON text each, so
//! the application answers a call the same way in either shell
//! (`af_api::agents`). Pure: the transports are the shells'.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A tool call, as af-mcp was given it, for the application to read and
/// answer: the tool, its arguments, the client that made it (MCP's
/// `clientInfo`) and when, by af-mcp's clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub tool: String,
    pub arguments: Option<Value>,
    /// The client's `name`: what the user's grants are kept by.
    pub client: Option<String>,
    /// The client's `title`, meant for people, when it gives one: what the
    /// application shows ("Claude Code" for `claude-code`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The af-mcp process that made it: a grant **Once** is for it (DL6).
    pub session: Option<String>,
    pub at: f64,
}

/// The application's answer to a [`Call`]: the tool's answer, or a refusal
/// with its code and arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "camelCase", deny_unknown_fields)]
pub enum Reply {
    Answer {
        answer: Value,
    },
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

impl Reply {
    /// Whether the application asked its user something for this call and
    /// the answer is not given yet: refused so, or answered with a node of
    /// several refused so (`record_reviews`, #1924).
    #[must_use]
    pub fn asks(&self) -> bool {
        match self {
            Self::Refused { code, .. } => crate::codes::asks(code),
            Self::Answer { answer } => (answer["reviews"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|each| each["refused"]["code"].as_str())
                .any(crate::codes::asks),
        }
    }
}

/// What a `record_reviews` answer comes to when each node was refused: the
/// code of one that waits on the user, else of the first (#1924). Such a
/// call did nothing, as one refused.
#[must_use]
pub fn none_recorded(answer: &serde_json::Value) -> Option<&str> {
    let codes: Vec<&str> = (answer.get("reviews")?.as_array()?.iter())
        .map(|each| each["refused"]["code"].as_str())
        .collect::<Option<_>>()?;
    let asks = codes.iter().find(|code| crate::codes::asks(code));
    asks.or_else(|| codes.first()).copied()
}

/// A call that is not one of the link's: af-mcp of another version.
pub const MALFORMED: &str = crate::codes::ARGUMENT;
