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

use std::collections::{BTreeMap, HashMap};

use sacm::model::{Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

use crate::contract::{self, LinkResult, LinkedFile, LinkedState};

/// What a linked file gave.
pub(crate) enum Linked {
    /// Read strictly, held read-only: never edited or written (SF5), with
    /// its view in the language it was last drawn in.
    Read(Box<Document>, Option<(String, af_gsn::view::View)>),
    /// Not read: the code of why, and the reader's code beneath it when the
    /// bytes did not read as SACM.
    Failed { code: String, cause: Option<String> },
}

/// The linked files of one opening of a case, by the `href`'s document part
/// as written.
#[derive(Default)]
pub(crate) struct LinkedFiles {
    files: BTreeMap<String, Linked>,
    /// The digest of each file read, of its bytes as handed in (SF6).
    digests: BTreeMap<String, String>,
    /// How large each file handed in is, read or not: together they are held
    /// to what one file is ([`LinkedFiles::link`]).
    sizes: BTreeMap<String, Size>,
}

/// How large a linked file is.
#[derive(Clone, Copy, Default)]
struct Size {
    bytes: usize,
    /// Its lines and the text its view repeats, as [`af_gsn::lines`] counts
    /// them; none for a file not read.
    lines: usize,
    repeated: usize,
    /// What the ids its read keeps can come to ([`af_gsn::lines::ids`]).
    ids: usize,
}

/// The most bytes the linked files of a case may have together, those handed
/// in and not read among them: one file under many spellings of its name is
/// as many files.
const LINKED_BYTES_MAX: usize = 64 * 1024 * 1024;

/// The document parts `document` cites by `href`, as written, in document
/// order, each once, with how many citations name it. An `href` whose
/// document part is empty names this document (an `XPointer`), not a file.
pub(crate) fn cited(document: &Document) -> Vec<(String, u32)> {
    let mut found: Vec<(String, u32)> = Vec::new();
    // Where each is in `found`: a file may cite very many.
    let mut places: HashMap<&str, usize> = HashMap::new();
    for element in document.elements() {
        for href in element.hrefs(ReferenceEnd::CitedElement) {
            let part = href.document();
            if part.is_empty() {
                continue;
            }
            let at = *places.entry(part).or_insert(found.len());
            match found.get_mut(at) {
                Some((_, count)) => *count += 1,
                None => found.push((part.to_owned(), 1)),
            }
        }
    }
    found
}

/// Whether `document`, an `href`'s document part, is a reference relative
/// to the case's folder (SF2): no scheme (`file:`, `https:`), not rooted
/// (`/`, `\`), no drive (`C:`), and no segment that, decoded, names a drive
/// or holds a separator (`sub/C:/x`, `C%3A%5Cx`), so it can only name a file
/// from that folder. Only such a file is read; any other is kept as it is
/// and never read, and nothing is fetched over a network.
pub fn is_relative(document: &str) -> bool {
    !document.is_empty()
        && !from_any_folder(document)
        && segments(document).is_some_and(|segments| !segments.is_empty())
}

/// Whether `document`, an `href`'s document part, names the same from any
/// folder: rooted, or with a scheme or a drive; or nothing but a query, which
/// names the case itself wherever it is. One that is neither this nor
/// [`is_relative`], as `a%3Ab.sacm`, names a file from the case's folder
/// that is not read here, and another from another folder (SF8, #1823).
pub fn from_any_folder(document: &str) -> bool {
    if document.starts_with(['/', '\\', '?']) {
        return true;
    }
    // RFC 3986 §3.1: a scheme is a letter, then letters, digits, `+`, `-`
    // or `.`, before the first `:`. A drive letter reads as one too.
    let before = document.split(['/', '\\', '?', '#']).next().unwrap_or("");
    before.split_once(':').is_some_and(|(scheme, _)| {
        let mut chars = scheme.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// The segments of the document part `document`, as names on disk: split at
/// `/` and `\` as written, the query left out, each segment's escapes then
/// decoded once (XMI holds the URI as written, `a%20b.sacm`), and `.` and
/// empty segments dropped. `None` when an escape is not UTF-8, or a segment
/// decoded holds `:`, `/` or `\`, which could name a drive or another
/// folder than the reference says.
pub(crate) fn segments(document: &str) -> Option<Vec<String>> {
    // A query is no part of a file's name.
    let path = document.split('?').next().unwrap_or_default();
    let mut found = Vec::new();
    for raw in path.split(['/', '\\']) {
        let segment = decode(raw)?;
        if segment.contains([':', '/', '\\']) {
            return None;
        }
        if !(segment.is_empty() || segment == ".") {
            found.push(segment);
        }
    }
    Some(found)
}

/// `text` with each `%XX` read as the byte it names, as UTF-8.
fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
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
    String::from_utf8(decoded).ok()
}

/// The path the document part `document` names from `folder`, the case's
/// folder: its [`segments`] joined, `..` kept. `None` for a reference that
/// is not relative ([`is_relative`]). Nothing is read or checked on disk:
/// the shell does that, and af-mcp checks the path, resolved, is inside a
/// folder it is allowed.
pub fn linked_path(folder: &std::path::Path, document: &str) -> Option<std::path::PathBuf> {
    if !is_relative(document) {
        return None;
    }
    let mut path = folder.to_path_buf();
    for segment in segments(document)? {
        path.push(segment);
    }
    Some(path)
}

/// Where the document part `document` names a file on this computer, with
/// the case in `folder`, to tell whether a file about to be written is that
/// one (SF5): of a reference that is not read ([`is_relative`]) too, as an
/// absolute path, a `file:` URL and `a%3Ab.sacm` (#1823). Never a path to
/// read a linked file from ([`linked_path`]), and one that may name another
/// computer, a share among them: a shell compares such a one by its words and
/// asks the system nothing of it. One that starts with two separators, however
/// written, is given as it is, not joined to `folder`; `\` is one on Windows
/// alone, and elsewhere a letter of a name as any other. `None` for one that
/// names no file: a web address, or the case itself.
pub fn local_path(folder: &std::path::Path, document: &str) -> Option<std::path::PathBuf> {
    // The `?` of Windows' `\\?\` begins no query.
    let verbatim = match document.as_bytes() {
        [b'/' | b'\\', b'/' | b'\\', b'?', b'/' | b'\\', ..] => 4,
        _ => 0,
    };
    let query = document[verbatim..].find('?');
    let path = &document[..query.map_or(document.len(), |at| verbatim + at)];
    let drive = |text: &str| {
        let bytes = text.as_bytes();
        cfg!(windows) && bytes.len() > 1 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
    };
    let path = match path.get(..5) {
        Some(scheme) if scheme.eq_ignore_ascii_case("file:") => {
            match path[5..].strip_prefix("//") {
                Some(after) => {
                    let (host, path) = after.split_at(after.find('/').unwrap_or(after.len()));
                    if host.is_empty() || host.eq_ignore_ascii_case("localhost") {
                        path.to_owned()
                    } else if drive(host) {
                        after.to_owned()
                    } else if cfg!(windows) {
                        format!("//{after}")
                    } else {
                        return None;
                    }
                }
                None => path[5..].to_owned(),
            }
        }
        _ if !path.starts_with(['/', '\\']) && from_any_folder(path) && !drive(path) => {
            return None;
        }
        _ => path.to_owned(),
    };
    // An escape that reads as no text is a name as it is written.
    let path = decode(&path).unwrap_or(path);
    // `/C:/x` is `C:/x`.
    let path = path
        .strip_prefix('/')
        .filter(|rest| drive(rest))
        .unwrap_or(&path);
    if path.is_empty() {
        return None;
    }
    let separates = |text: &str| text.starts_with('/') || (cfg!(windows) && text.starts_with('\\'));
    let doubled = separates(path) && separates(&path[1..]);
    Some(if doubled {
        path.into()
    } else {
        folder.join(path)
    })
}

/// The document part of every `href` the XMI `xmi` holds, as written, in
/// the order first written, each once: of every end, proxy and expression,
/// as a save writes them (module files plan SF8), so that a save to another
/// folder finds every one it must rewrite. An `href` of this document (an
/// empty document part) is left out. Only an `href` attribute of a tag is
/// read: text that says `href="..."` is not one.
pub fn href_documents(xmi: &str) -> Vec<String> {
    href_counts(xmi).into_iter().map(|(part, _)| part).collect()
}

/// [`href_documents`], with how many `href`s name each.
pub(crate) fn href_counts(xmi: &str) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    for value in href_values(xmi) {
        let value = unescape(value);
        // A type, `sacm:<Class>`, and one space, may come first.
        let uri = value.rsplit(' ').next().unwrap_or_default();
        let part = uri.split('#').next().unwrap_or_default();
        if part.is_empty() {
            continue;
        }
        if let Some(at) = places.get(part) {
            found[*at].1 += 1;
        } else {
            places.insert(part.to_owned(), found.len());
            found.push((part.to_owned(), 1));
        }
    }
    found
}

/// [`href_documents`] of `document`, as [`follows`] counts them: those of its
/// expressions, and of what it keeps of another tool, too.
pub(crate) fn parts_in(document: &Document) -> Vec<String> {
    af_review::report::written(document)
        .map(|xmi| href_documents(&xmi))
        .unwrap_or_default()
}

/// Whether every `href` `document` holds that names another file from another
/// folder ([`from_any_folder`]) is told a name from there by `documents` (SF8): one named anew in an end alone,
/// where an edit can rewrite it.
pub(crate) fn follows(document: &Document, documents: &[af_session::Relinked]) -> bool {
    let Ok(xmi) = af_review::report::written(document) else {
        return false;
    };
    href_counts(&xmi).into_iter().all(|(part, count)| {
        from_any_folder(&part)
            || documents
                .iter()
                .find(|each| each.from == part)
                .is_some_and(|each| each.from == each.to || count <= end_count(document, &part))
    })
}

/// How many `href`s of the ends of `document`'s elements name the file
/// `part`: the ones a save to another folder rewrites (SF8).
pub(crate) fn end_count(document: &Document, part: &str) -> usize {
    document
        .elements()
        .map(|element| {
            ReferenceEnd::ALL
                .iter()
                .map(|end| {
                    element
                        .hrefs(*end)
                        .iter()
                        .filter(|href| href.document() == part)
                        .count()
                })
                .sum::<usize>()
        })
        .sum()
}

/// The value, as written, of every `href` attribute of a tag of `xmi`. In
/// XML text a `<` always begins markup, and in a tag a `"` always begins
/// or ends an attribute value; a comment or a processing instruction is
/// passed over whole.
fn href_values(xmi: &str) -> Vec<&str> {
    let mut values = Vec::new();
    let bytes = xmi.as_bytes();
    let mut at = 0;
    while let Some(open) = xmi[at..].find('<') {
        at += open + 1;
        if xmi[at..].starts_with("!--") {
            at = xmi[at..].find("-->").map_or(xmi.len(), |end| at + end + 3);
            continue;
        }
        if xmi[at..].starts_with('?') || xmi[at..].starts_with('!') {
            at = xmi[at..].find('>').map_or(xmi.len(), |end| at + end + 1);
            continue;
        }
        // In the tag: names, `=`, and quoted values, to its `>`.
        let mut name_start = at;
        while at < bytes.len() && bytes[at] != b'>' {
            match bytes[at] {
                b'"' | b'\'' => {
                    let quote = bytes[at];
                    let start = at + 1;
                    let end = xmi[start..]
                        .find(char::from(quote))
                        .map_or(xmi.len(), |end| start + end);
                    // `href="…"` or `href = "…"`, after the tag's name or
                    // the last value.
                    let before = xmi[name_start..at].trim_end();
                    let name = before.strip_suffix('=').unwrap_or_default().trim_end();
                    if name.rsplit(XML_SPACE).next() == Some("href") {
                        values.push(&xmi[start..end]);
                    }
                    at = end + 1;
                    name_start = at;
                }
                _ => at += 1,
            }
        }
    }
    values
}

/// White space between the attributes of a tag (XML 1.0 §2.3).
const XML_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// An XML attribute's value with its predefined entities and its character
/// references read; any other `&` as written.
fn unescape(value: &str) -> String {
    let mut read = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        read.push_str(&rest[..at]);
        rest = &rest[at..];
        let named = rest.find(';').and_then(|end| {
            let named = match &rest[1..end] {
                "quot" => '"',
                "apos" => '\'',
                "lt" => '<',
                "gt" => '>',
                "amp" => '&',
                other => {
                    let number = other.strip_prefix('#')?;
                    let number = match number.strip_prefix('x') {
                        Some(hex) => u32::from_str_radix(hex, 16),
                        None => number.parse(),
                    };
                    char::from_u32(number.ok()?)?
                }
            };
            Some((named, end + 1))
        });
        let (named, end) = named.unwrap_or(('&', 1));
        read.push(named);
        rest = &rest[end..];
    }
    read.push_str(rest);
    read
}

/// The relative reference that names a file by `segments`, the names on
/// its way from a folder (`..` to go up), as an `href`'s document part
/// (module files plan SF8): joined by `/`, each escaped where a name holds
/// what a URI reference would read otherwise (`%`, `#`, `?`, a space or a
/// control character). `None` for no segment, or one holding `/`, `\` or
/// `:`, which no relative reference names.
pub fn uri_of(segments: &[String]) -> Option<String> {
    if segments.is_empty() {
        return None;
    }
    let mut uri = String::new();
    for (at, segment) in segments.iter().enumerate() {
        if segment.is_empty() || segment.contains(['/', '\\', ':']) {
            return None;
        }
        if at > 0 {
            uri.push('/');
        }
        for c in segment.chars() {
            if matches!(c, '%' | '#' | '?' | '"' | '<' | '>') || c.is_whitespace() || c.is_control()
            {
                let mut bytes = [0; 4];
                for byte in c.encode_utf8(&mut bytes).bytes() {
                    uri.push_str(&format!("%{byte:02X}"));
                }
            } else {
                uri.push(c);
            }
        }
    }
    Some(uri)
}

impl LinkedFiles {
    /// The document part of each file read or tried.
    pub(crate) fn parts(&self) -> impl Iterator<Item = &String> {
        self.files.keys()
    }

    /// The files read or tried kept under the document parts a save to
    /// another folder rewrote them to (SF8): each is the same file. One
    /// `documents` does not tell of has no name from there, where its old
    /// one would be another file's: it is as not read. So are two readings of
    /// one file that differ and come to one name: which of them the file
    /// holds is not known (#1823). Whether any is now
    /// read or tried under another name than before, or not at all.
    pub(crate) fn rename(&mut self, documents: &[af_session::Relinked]) -> bool {
        let mut moved = false;
        let mut renamed = BTreeMap::new();
        let mut differ: Vec<String> = Vec::new();
        // Taken from the old names into a map of the new, so that a new
        // name that is another file's old one takes nothing of that file's.
        let mut digests = std::mem::take(&mut self.digests);
        let mut sizes = std::mem::take(&mut self.sizes);
        for (part, file) in std::mem::take(&mut self.files) {
            let Some(to) = documents
                .iter()
                .find(|each| each.from == part)
                .map(|each| each.to.clone())
            else {
                moved = true;
                continue;
            };
            moved |= to != part;
            if let (Some(one), Some(other)) = (self.digests.get(&to), digests.get(&part))
                && one != other
            {
                differ.push(to.clone());
            }
            // Two spellings of one file named anew alike: the one read is
            // kept, but where the other was too much with what cites it, as
            // both cite the one now.
            let too_much = |file: &Linked| matches!(file, Linked::Failed { code, .. } if code == contract::LINKED_TOO_MUCH);
            let keeps = match renamed.get(&to) {
                Some(one) if too_much(one) => true,
                Some(Linked::Read(..)) => matches!(file, Linked::Failed { .. }) && !too_much(&file),
                _ => false,
            };
            if !keeps {
                match digests.remove(&part) {
                    Some(digest) => {
                        self.digests.insert(to.clone(), digest);
                    }
                    None => {
                        self.digests.remove(&to);
                    }
                }
                self.sizes
                    .insert(to.clone(), sizes.remove(&part).unwrap_or_default());
                renamed.insert(to, file);
            }
        }
        for to in &differ {
            renamed.remove(to);
            self.sizes.remove(to);
            self.digests.remove(to);
        }
        self.files = renamed;
        moved
    }

    /// Each file read, by its document part, with the SHA-256 digest of its
    /// bytes as read (SF6): what the review checks a proposal's against.
    pub(crate) fn digests(&self) -> Vec<af_review::LinkedDigest> {
        self.digests
            .iter()
            .map(|(document, digest)| af_review::LinkedDigest {
                document: document.clone(),
                digest: digest.clone(),
            })
            .collect()
    }

    /// Each file `document` cites, with what it gave so far, and whether
    /// one read differs from what `recorded` (a report's or a recovery
    /// copy's) says it was (SF6).
    pub(crate) fn list(
        &self,
        document: &Document,
        recorded: &[af_review::LinkedDigest],
    ) -> Vec<LinkedFile> {
        // The first said of each file counts.
        let mut then: HashMap<&str, &str> = HashMap::new();
        for each in recorded {
            then.entry(&each.document).or_insert(&each.digest);
        }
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
                        Some(Linked::Read(..)) => (LinkedState::Read, None, None),
                        Some(Linked::Failed { code, cause }) => {
                            (LinkedState::Failed, Some(code.clone()), cause.clone())
                        }
                    }
                };
                let changed = match (self.digests.get(&part), then.get(part.as_str())) {
                    (Some(now), Some(then)) => now != then,
                    _ => false,
                };
                LinkedFile {
                    document: part,
                    citations,
                    state,
                    code,
                    cause,
                    path: None,
                    changed,
                }
            })
            .collect()
    }

    /// Reads `bytes` as the file `part` names, which `document` must cite
    /// by a relative reference: strictly, as a case is opened (D8). What it
    /// gave replaces what that file gave before. Refused when the files of
    /// the case together would be more than is read, or hold or repeat more
    /// than one file is opened with (FL2 of the threat model).
    pub(crate) fn link(&mut self, document: &Document, part: &str, bytes: &[u8]) -> LinkResult {
        if let Err(code) = cites(document, part) {
            return LinkResult::Refused {
                code: code.to_owned(),
                cause: None,
            };
        }
        let too_much = || LinkResult::Refused {
            code: crate::contract::LINKED_TOO_MUCH.to_owned(),
            cause: None,
        };
        let others = self.others(part);
        let mut size = Size {
            bytes: bytes.len(),
            ..Size::default()
        };
        // The bytes first: counting the ids reads them all.
        let ids = (others.bytes.saturating_add(bytes.len()) <= LINKED_BYTES_MAX)
            .then(|| af_gsn::lines::ids(bytes))
            .filter(|ids| others.ids.saturating_add(*ids) <= af_gsn::lines::IDS_MAX);
        let Some(ids) = ids else {
            self.fail(document, part, contract::LINKED_TOO_MUCH);
            self.sizes.insert(part.to_owned(), size);
            return too_much();
        };
        match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
            Ok(output) => {
                let linked = output.into_document();
                // Its view is made as soon as it is read.
                let read = Size {
                    lines: af_gsn::lines::lines(&linked),
                    repeated: af_gsn::lines::repeated(&linked),
                    ids,
                    ..size
                };
                // The case's own view repeats its own text beside theirs.
                let repeated = af_gsn::lines::repeated(document)
                    .saturating_add(others.repeated)
                    .saturating_add(read.repeated);
                if others.lines.saturating_add(read.lines) > af_gsn::lines::LINES_MAX
                    || repeated.saturating_add(self.repeated_with(document, part, &linked))
                        > af_gsn::lines::REPEATED_MAX
                {
                    self.fail(document, part, contract::LINKED_TOO_MUCH);
                    self.sizes.insert(part.to_owned(), size);
                    return too_much();
                }
                size = read;
                let elements = u32::try_from(linked.elements().count()).unwrap_or(u32::MAX);
                self.sizes.insert(part.to_owned(), size);
                self.files
                    .insert(part.to_owned(), Linked::Read(Box::new(linked), None));
                self.digests
                    .insert(part.to_owned(), crate::recovery::digest(bytes));
                LinkResult::Read {
                    document: part.to_owned(),
                    elements,
                }
            }
            Err(error) => {
                self.digests.remove(part);
                self.sizes.insert(part.to_owned(), size);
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
        if cites(document, part).is_err() || !contract::LINKED_CODES.contains(&code) {
            return false;
        }
        self.files.insert(
            part.to_owned(),
            Linked::Failed {
                code: code.to_owned(),
                cause: None,
            },
        );
        self.digests.remove(part);
        self.sizes.remove(part);
        true
    }

    /// How large the files handed in are together, but for `part`, which is
    /// handed in again.
    fn others(&self, part: &str) -> Size {
        self.sizes.iter().filter(|(name, _)| *name != part).fold(
            Size::default(),
            |sum, (_, size)| Size {
                bytes: sum.bytes.saturating_add(size.bytes),
                lines: sum.lines.saturating_add(size.lines),
                repeated: sum.repeated.saturating_add(size.repeated),
                ids: sum.ids.saturating_add(size.ids),
            },
        )
    }

    /// The text of the files read, with `read` as `part`, that the elements
    /// of `document` that cite into them would repeat.
    fn repeated_with(&self, document: &Document, part: &str, read: &Document) -> usize {
        // Their texts are looked up, not their views: `read` has none yet.
        let view = af_gsn::view::View::default();
        let mut linked = af_gsn::view::Linked::default();
        for (name, file) in &self.files {
            if let Linked::Read(held, _) = file
                && name != part
            {
                linked.read(name, held, &view);
            }
        }
        linked.read(part, read, &view);
        af_gsn::lines::repeated_of_linked(document, &linked)
    }

    /// Whether any file is read: only then does the view draw an element
    /// that cites into one as away (SF3), which a view without the files
    /// draws neutral (AF-VIEW-020).
    pub(crate) fn any_read(&self) -> bool {
        self.files
            .values()
            .any(|file| matches!(file, Linked::Read(..)))
    }

    /// Forgets every file read or tried: each is asked for again.
    pub(crate) fn forget(&mut self) {
        self.files.clear();
        self.digests.clear();
        self.sizes.clear();
    }

    /// Draws each file read in `language`, unless it is drawn in it
    /// already: what [`LinkedFiles::linked`] then gives.
    pub(crate) fn draw(&mut self, language: &str) {
        for linked in self.files.values_mut() {
            if let Linked::Read(document, drawn) = linked
                && drawn.as_ref().is_none_or(|(was, _)| was != language)
            {
                *drawn = Some((language.to_owned(), af_gsn::view::view(document, language)));
            }
        }
    }

    /// What the view reads through (SF3): each file read, with its view as
    /// last drawn, and each tried and not read. A file not asked for is not
    /// in it, and keeps AF-VIEW-020.
    pub(crate) fn linked(&self) -> af_gsn::view::Linked<'_> {
        let mut linked = af_gsn::view::Linked::default();
        for (part, file) in &self.files {
            match file {
                Linked::Read(document, Some((_, view))) => linked.read(part, document, view),
                Linked::Read(_, None) => {}
                Linked::Failed { .. } => linked.failed(part),
            }
        }
        linked
    }

    /// The GSN view of `document`, a state of the case open (the case, a
    /// proposal or what one leaves), read through to the files read as
    /// last drawn: every view af-api makes of the case is this one, so
    /// that what it compares and what an agent reads agree with what is
    /// shown.
    pub(crate) fn view(
        &self,
        document: &sacm::model::Document,
        language: &str,
    ) -> af_gsn::view::View {
        af_gsn::view::view_linked(document, language, &self.linked())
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
    use super::{
        Linked, LinkedFiles, href_documents, is_relative, linked_path, local_path, segments, uri_of,
    };
    use std::path::Path;

    /// SF6: renamed by a save to another folder where one file's new name
    /// is another's old one, each keeps its own digest.
    #[test]
    fn a_rename_keeps_each_files_digest_with_it() {
        let mut files = LinkedFiles::default();
        for (part, digest) in [("a.sacm", "sha256:aa"), ("b.sacm", "sha256:bb")] {
            files.files.insert(
                part.to_owned(),
                Linked::Read(Box::new(sacm::model::Document::new()), None),
            );
            files.digests.insert(part.to_owned(), digest.to_owned());
        }
        let named = |from: &str, to: &str| af_session::Relinked {
            from: from.to_owned(),
            to: to.to_owned(),
        };
        let digests = |files: &LinkedFiles| {
            files
                .digests()
                .into_iter()
                .map(|each| format!("{} {}", each.document, each.digest))
                .collect::<Vec<_>>()
        };
        assert!(files.rename(&[named("a.sacm", "b.sacm"), named("b.sacm", "c.sacm")]));
        assert_eq!(digests(&files), ["b.sacm sha256:aa", "c.sacm sha256:bb"]);
        // Names exchanged are names changed (#1823).
        assert!(files.rename(&[named("b.sacm", "c.sacm"), named("c.sacm", "b.sacm")]));
        assert_eq!(digests(&files), ["b.sacm sha256:bb", "c.sacm sha256:aa"]);
        assert!(!files.rename(&[named("b.sacm", "b.sacm"), named("c.sacm", "c.sacm")]));
        assert!(files.rename(&[named("b.sacm", "b.sacm")]));
    }

    /// One spelling was read, and another refused as too much with all that
    /// cites it: under one name both cite it, so it is not read.
    #[test]
    fn a_file_too_much_under_one_spelling_is_not_read_under_the_name_both_get() {
        let named = |from: &str| af_session::Relinked {
            from: from.to_owned(),
            to: "c.sacm".to_owned(),
        };
        for (read, refused) in [("a.sacm", "b.sacm"), ("b.sacm", "a.sacm")] {
            let mut files = LinkedFiles::default();
            files.files.insert(
                read.to_owned(),
                Linked::Read(Box::new(sacm::model::Document::new()), None),
            );
            files
                .digests
                .insert(read.to_owned(), "sha256:aa".to_owned());
            files.files.insert(
                refused.to_owned(),
                Linked::Failed {
                    code: crate::contract::LINKED_TOO_MUCH.to_owned(),
                    cause: None,
                },
            );
            files.rename(&[named("a.sacm"), named("b.sacm")]);
            assert!(matches!(files.files["c.sacm"], Linked::Failed { .. }));
            assert!(files.digests().is_empty());
        }
    }

    #[test]
    fn every_href_of_a_file_is_found_with_its_document_part() {
        let xmi = r##"<a><citedElement href="b%20c.sacm#x" /><participantPackage href="sacm:ArgumentPackageInterface ../d.sacm#api"/>
            <argumentPackage href="e&amp;f.sacm#p"/><citedElement href="b%20c.sacm#y" /><x href="#xpointer(/)"/>
            <value content="see href=&quot;g.sacm#z&quot;">and href="h.sacm#t" in text</value><!-- href="i.sacm" --></a>"##;
        assert_eq!(href_documents(xmi), ["b%20c.sacm", "../d.sacm", "e&f.sacm"]);
        // As XML allows it and no save of ours writes it (#1823).
        let xmi = "<a><x\thref = 'a.sacm#1'/><y b='1'\n href\n=\n\"b&#46;s&#x61;cm#2\" /><z x:href='c.sacm'/><w href='d&e&#xZ;.sacm'/></a>";
        assert_eq!(href_documents(xmi), ["a.sacm", "b.sacm", "d&e&"]);
    }

    #[test]
    fn a_path_from_a_folder_is_written_as_a_reference_that_names_it_again() {
        let names = |list: &[&str]| {
            list.iter()
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>()
        };
        for path in [
            names(&["..", "..", "src", "steering v2.sacm"]),
            names(&["a#b?c%d.sacm"]),
            names(&["日本語.sacm"]),
        ] {
            let uri = uri_of(&path).expect("a reference");
            assert!(is_relative(&uri), "{uri}");
            assert_eq!(segments(&uri), Some(path), "{uri}");
        }
        assert_eq!(
            uri_of(&names(&["..", "steering v2.sacm"])).as_deref(),
            Some("../steering%20v2.sacm")
        );
        assert_eq!(uri_of(&[]), None);
        assert_eq!(uri_of(&names(&["C:", "x.sacm"])), None);
    }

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
        // A drive or a separator inside a segment never leaves the folder.
        assert_eq!(linked_path(folder, "sub/C:/x.sacm"), None);
        assert_eq!(linked_path(folder, "C%3A%5Cx.sacm"), None);
        assert_eq!(linked_path(folder, "x%2Fy.sacm"), None);
        // The query is dropped before decoding, so an escaped `?` is a name.
        assert_eq!(
            linked_path(folder, "steering.sacm?v=2"),
            Some(folder.join("steering.sacm"))
        );
        assert_eq!(
            linked_path(folder, "a%3Fb.sacm"),
            Some(folder.join("a?b.sacm"))
        );
        assert_eq!(linked_path(folder, "x%2.sacm"), None);
    }

    #[test]
    fn a_reference_that_is_not_read_still_names_a_place() {
        let folder = Path::new("cases");
        for (document, place) in [
            ("m/a%20b.sacm?v=1", folder.join("m/a b.sacm")),
            ("a%3Ab.sacm", folder.join("a:b.sacm")),
            ("x%2Fy.sacm", folder.join("x/y.sacm")),
            ("x%2.sacm", folder.join("x%2.sacm")),
            ("/home/a.sacm", Path::new("/home/a.sacm").into()),
            (
                "file:///home/a%20b.sacm",
                Path::new("/home/a b.sacm").into(),
            ),
            ("file:/home/a.sacm", Path::new("/home/a.sacm").into()),
        ] {
            // On Windows `a:` is a drive, and its path the path.
            assert_eq!(local_path(folder, document), Some(place), "{document}");
        }
        for document in ["", "?v=1", "https://example.org/x.sacm", "urn:x"] {
            assert_eq!(local_path(folder, document), None, "{document}");
        }
        #[cfg(windows)]
        for (document, place) in [
            ("C:/a.sacm", "C:/a.sacm"),
            ("file:///C:/a.sacm", "C:/a.sacm"),
            ("file://C:/a.sacm", "C:/a.sacm"),
            ("file://server/share/a.sacm", "//server/share/a.sacm"),
        ] {
            assert_eq!(
                local_path(folder, document),
                Some(Path::new(place).into()),
                "{document}"
            );
        }
        #[cfg(not(windows))]
        {
            assert_eq!(local_path(folder, "file://server/a.sacm"), None);
            for name in [r"\\server\share\a.sacm", r"\/server\a.sacm"] {
                assert_eq!(local_path(folder, name), Some(folder.join(name)), "{name}");
            }
        }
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
