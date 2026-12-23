//! The change file (WC5): a small JSON file any tool or CI job can write.
//! The user opens it; nothing is fetched.

use std::collections::HashSet;
use std::fmt;

use serde::Deserialize;
use serde_json::Value;

/// What `format` says in every change file.
pub const FORMAT: &str = "assurance-forge-changes";
/// The version of the format this reads.
pub const VERSION: u64 = 1;
/// The largest file read: far above a list of every part of a product, and
/// small enough that a wrong file chosen is refused at once.
pub const LARGEST: usize = 4 * 1024 * 1024;

/// A change file, read and checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeFile {
    /// What is proposed, such as "Design baseline 4.3".
    pub name: String,
    /// When it was made, as written.
    pub made_at: Option<String>,
    /// At which version each input is now, in the file's order; no key twice.
    pub inputs: Vec<ChangedInput>,
}

/// One input as the file gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedInput {
    /// What the case's `assuranceForge.input` holds (V37).
    pub key: String,
    pub version: String,
    /// What changed, in the words of whoever made the file.
    pub note: Option<String>,
}

/// Why a file is not read as a change file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It is larger than [`LARGEST`].
    TooLarge,
    /// It is not JSON, or not of the shape of a change file: a field
    /// missing, or of another type.
    NotRead { why: String },
    /// Its `format` is not [`FORMAT`]: another kind of file.
    OtherFormat,
    /// It is of a version of the format this does not read.
    OtherVersion { version: String },
    /// It has no name.
    NoName,
    /// It names no input, so it could change nothing.
    NoInputs,
    /// An input, by its place from 1, has no key.
    NoKey { at: usize },
    /// The input with `key` has no version.
    NoVersion { key: String },
    /// It names `key` twice, so what it says of it is not certain.
    KeyTwice { key: String },
}

impl Refusal {
    /// The stable code the interface has words for.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "AF-CHANGE-001",
            Self::NotRead { .. } => "AF-CHANGE-002",
            Self::OtherFormat => "AF-CHANGE-003",
            Self::OtherVersion { .. } => "AF-CHANGE-004",
            Self::NoName => "AF-CHANGE-005",
            Self::NoInputs => "AF-CHANGE-006",
            Self::NoKey { .. } => "AF-CHANGE-007",
            Self::NoVersion { .. } => "AF-CHANGE-008",
            Self::KeyTwice { .. } => "AF-CHANGE-009",
        }
    }
}

impl Refusal {
    /// What its words name: at most one, a key, a place or a reason.
    #[must_use]
    pub fn arguments(&self) -> Vec<String> {
        match self {
            Self::NotRead { why } => vec![why.clone()],
            Self::OtherVersion { version } => vec![version.clone()],
            Self::NoKey { at } => vec![at.to_string()],
            Self::NoVersion { key } | Self::KeyTwice { key } => vec![key.clone()],
            Self::TooLarge | Self::OtherFormat | Self::NoName | Self::NoInputs => Vec::new(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())?;
        for argument in self.arguments() {
            write!(out, ": {argument}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refusal {}

/// What says how to read the rest.
#[derive(Deserialize)]
struct Head {
    format: Option<Value>,
    version: Option<Value>,
}

#[derive(Deserialize)]
struct Raw {
    name: String,
    #[serde(rename = "madeAt")]
    made_at: Option<String>,
    inputs: Vec<RawInput>,
}

#[derive(Deserialize)]
struct RawInput {
    key: String,
    version: String,
    note: Option<String>,
}

/// Reads a change file. The format and its version are judged before the
/// rest, so that a file of a later version is said to be that and not
/// broken. A field it does not know is passed over: a tool may add its own.
///
/// # Errors
///
/// See [`Refusal`]. A file is read whole or not at all.
pub fn read(bytes: &[u8]) -> Result<ChangeFile, Refusal> {
    if bytes.len() > LARGEST {
        return Err(Refusal::TooLarge);
    }
    // Some tools on Windows begin a UTF-8 file with a byte order mark.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let not_read = |error: serde_json::Error| Refusal::NotRead {
        why: error.to_string(),
    };
    // Read from the bytes each time, not from a `Value`, which would keep the
    // last of a field given twice and say nothing of the first.
    let head: Head = serde_json::from_slice(bytes).map_err(not_read)?;
    if head.format.as_ref().and_then(Value::as_str) != Some(FORMAT) {
        return Err(Refusal::OtherFormat);
    }
    match head.version.as_ref() {
        Some(version) if version.as_u64() == Some(VERSION) => {}
        version => {
            return Err(Refusal::OtherVersion {
                version: version.map(Value::to_string).unwrap_or_default(),
            });
        }
    }
    let raw: Raw = serde_json::from_slice(bytes).map_err(not_read)?;
    let name = raw.name.trim().to_owned();
    if name.is_empty() {
        return Err(Refusal::NoName);
    }
    if raw.inputs.is_empty() {
        return Err(Refusal::NoInputs);
    }
    let said = |text: Option<String>| {
        text.map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    let mut seen = HashSet::new();
    let mut inputs = Vec::with_capacity(raw.inputs.len());
    for (at, input) in raw.inputs.into_iter().enumerate() {
        let key = input.key.trim().to_owned();
        if key.is_empty() {
            return Err(Refusal::NoKey { at: at + 1 });
        }
        let version = input.version.trim().to_owned();
        if version.is_empty() {
            return Err(Refusal::NoVersion { key });
        }
        if !seen.insert(key.clone()) {
            return Err(Refusal::KeyTwice { key });
        }
        inputs.push(ChangedInput {
            key,
            version,
            note: said(input.note),
        });
    }
    Ok(ChangeFile {
        name,
        made_at: said(raw.made_at),
        inputs,
    })
}
