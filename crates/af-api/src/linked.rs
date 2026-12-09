//! The files the open case cites by `href`, opened beside it read-only
//! (`docs/roadmap/modular-files.md`, SF1 b, SF2): which they are, and what
//! each gave when a shell handed in its bytes.
//!
//! The core reads no file. A shell finds one, asks the user, and hands in
//! its bytes ([`crate::Core::link_file`]), or says why it has none
//! ([`crate::Core::link_failed`]): the desktop from the case's folder, the
//! browser from a file the user picks or drops, af-mcp only inside the
//! folders it is allowed. Nothing is remembered from one opening of the case
//! to the next, so each opening asks again.

use std::collections::BTreeMap;

use sacm::model::{Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

use crate::contract::{self, LinkResult, LinkedFile, LinkedState};

/// What a linked file gave.
pub(crate) enum Linked {
    /// Read strictly, held read-only: never edited or written (SF5).
    Read(Box<Document>),
    /// Not read: the code of why, and the reader's code beneath it when the
    /// bytes did not read as SACM.
    Failed { code: String, cause: Option<String> },
}

/// The linked files of one opening of a case, by the `href`'s document part
/// as written.
#[derive(Default)]
pub(crate) struct LinkedFiles {
    files: BTreeMap<String, Linked>,
}

/// The document parts `document` cites by `href`, as written, in document
/// order, each once, with how many citations name it. An `href` whose
/// document part is empty names this document (an `XPointer`), not a file.
pub(crate) fn cited(document: &Document) -> Vec<(String, u32)> {
    let mut found: Vec<(String, u32)> = Vec::new();
    for element in document.elements() {
        for href in element.hrefs(ReferenceEnd::CitedElement) {
            let part = href.document();
            if part.is_empty() {
                continue;
            }
            match found.iter_mut().find(|(seen, _)| seen == part) {
                Some((_, count)) => *count += 1,
                None => found.push((part.to_owned(), 1)),
            }
        }
    }
    found
}

/// Whether `document`, an `href`'s document part, is a reference relative
/// to the case's folder (SF2): no scheme (`file:`, `https:`), not rooted
/// (`/`, `\`), no drive (`C:`). Only such a file is read; an absolute one is
/// kept as it is and never read, and nothing is fetched over a network.
pub fn is_relative(document: &str) -> bool {
    if document.is_empty() || document.starts_with(['/', '\\']) {
        return false;
    }
    // RFC 3986 §3.1: a scheme is a letter, then letters, digits, `+`, `-`
    // or `.`, before the first `:`. A drive letter reads as one too.
    let before = document.split(['/', '\\', '?', '#']).next().unwrap_or("");
    match before.split_once(':') {
        None => true,
        Some((scheme, _)) => {
            let mut chars = scheme.chars();
            !(chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
        }
    }
}

/// The path the document part `document` names from `folder`, the case's
/// folder: its percent-escapes decoded (XMI holds the URI as written,
/// `a%20b.sacm`), its `/` separators the system's. `None` for a reference
/// that is not relative ([`is_relative`]), or whose escapes are not UTF-8.
/// Nothing is read or checked on disk: the shell does that, and af-mcp
/// checks the path, resolved, is inside a folder it is allowed.
pub fn linked_path(folder: &std::path::Path, document: &str) -> Option<std::path::PathBuf> {
    if !is_relative(document) {
        return None;
    }
    let bytes = document.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = std::str::from_utf8(bytes.get(at + 1..at + 3)?).ok()?;
            decoded.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            decoded.push(bytes[at]);
            at += 1;
        }
    }
    let decoded = String::from_utf8(decoded).ok()?;
    // A query is no part of a file's name.
    let decoded = decoded.split('?').next().unwrap_or_default();
    let mut path = folder.to_path_buf();
    for segment in decoded.split(['/', '\\']) {
        match segment {
            "" | "." => {}
            _ => path.push(segment),
        }
    }
    Some(path)
}

impl LinkedFiles {
    /// Each file `document` cites, with what it gave so far.
    pub(crate) fn list(&self, document: &Document) -> Vec<LinkedFile> {
        cited(document)
            .into_iter()
            .map(|(part, citations)| {
                let (state, code, cause) = if !is_relative(&part) {
                    (
                        LinkedState::Failed,
                        Some(contract::LINKED_NOT_RELATIVE.to_owned()),
                        None,
                    )
                } else {
                    match self.files.get(&part) {
                        None => (LinkedState::Unread, None, None),
                        Some(Linked::Read(_)) => (LinkedState::Read, None, None),
                        Some(Linked::Failed { code, cause }) => {
                            (LinkedState::Failed, Some(code.clone()), cause.clone())
                        }
                    }
                };
                LinkedFile {
                    document: part,
                    citations,
                    state,
                    code,
                    cause,
                    path: None,
                }
            })
            .collect()
    }

    /// Reads `bytes` as the file `part` names, which `document` must cite
    /// by a relative reference: strictly, as a case is opened (D8). What it
    /// gave replaces what that file gave before.
    pub(crate) fn link(&mut self, document: &Document, part: &str, bytes: &[u8]) -> LinkResult {
        if let Err(code) = cites(document, part) {
            return LinkResult::Refused {
                code: code.to_owned(),
                cause: None,
            };
        }
        match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
            Ok(output) => {
                let linked = output.into_document();
                let elements = u32::try_from(linked.elements().count()).unwrap_or(u32::MAX);
                self.files
                    .insert(part.to_owned(), Linked::Read(Box::new(linked)));
                LinkResult::Read {
                    document: part.to_owned(),
                    elements,
                }
            }
            Err(error) => {
                let cause = Some(error.code().as_str().to_owned());
                self.files.insert(
                    part.to_owned(),
                    Linked::Failed {
                        code: contract::LINKED_NOT_SACM.to_owned(),
                        cause: cause.clone(),
                    },
                );
                LinkResult::Refused {
                    code: contract::LINKED_NOT_SACM.to_owned(),
                    cause,
                }
            }
        }
    }

    /// Records that the shell has no bytes for `part`, by `code` (one of
    /// the shells' `AF-LINKED-*`). False, and nothing recorded, for a file
    /// `document` does not cite by a relative reference.
    pub(crate) fn fail(&mut self, document: &Document, part: &str, code: &str) -> bool {
        if cites(document, part).is_err() {
            return false;
        }
        self.files.insert(
            part.to_owned(),
            Linked::Failed {
                code: code.to_owned(),
                cause: None,
            },
        );
        true
    }

    /// The documents read, by document part: what reading through (SF3)
    /// reads.
    #[allow(dead_code)]
    pub(crate) fn documents(&self) -> impl Iterator<Item = (&str, &Document)> {
        self.files.iter().filter_map(|(part, linked)| match linked {
            Linked::Read(document) => Some((part.as_str(), document.as_ref())),
            Linked::Failed { .. } => None,
        })
    }
}

/// Whether `document` cites `part` by a relative reference, or the code of
/// why not.
fn cites(document: &Document, part: &str) -> Result<(), &'static str> {
    if !cited(document).iter().any(|(seen, _)| seen == part) {
        return Err(contract::LINKED_NOT_CITED);
    }
    if !is_relative(part) {
        return Err(contract::LINKED_NOT_RELATIVE);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{is_relative, linked_path};
    use std::path::Path;

    #[test]
    fn a_relative_reference_names_a_path_from_the_cases_folder() {
        let folder = Path::new("cases");
        assert_eq!(
            linked_path(folder, "modules/steering%20v2.sacm"),
            Some(folder.join("modules").join("steering v2.sacm"))
        );
        assert_eq!(
            linked_path(folder, "../shared/x.sacm"),
            Some(folder.join("..").join("shared").join("x.sacm"))
        );
        assert_eq!(linked_path(folder, "./x.sacm"), Some(folder.join("x.sacm")));
        assert_eq!(linked_path(folder, "https://example.org/x.sacm"), None);
        assert_eq!(linked_path(folder, "%FF.sacm"), None);
        assert_eq!(linked_path(folder, "x%2.sacm"), None);
    }

    #[test]
    fn only_a_reference_relative_to_the_folder_is_read() {
        for relative in [
            "steering.sacm",
            "modules/steering.sacm.xmi",
            "../shared/steering.sacm",
            "a%20b.sacm",
            "./x.sacm",
        ] {
            assert!(is_relative(relative), "{relative}");
        }
        for absolute in [
            "",
            "/home/a/steering.sacm",
            "\\\\server\\share\\x.sacm",
            "C:/cases/x.sacm",
            "c:\\cases\\x.sacm",
            "file:///C:/cases/x.sacm",
            "https://example.org/x.sacm",
            "urn:x",
            "x:y/../z.sacm",
        ] {
            assert!(!is_relative(absolute), "{absolute}");
        }
    }
}
