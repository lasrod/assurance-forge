//! The file a Solution or a Context cites, read for an agent (#1025; MF26
//! in `ARCHITECTURE.md`).
//!
//! Whoever answers for the case gives its location (`CitedLocation`): af-mcp's
//! own core on a file, or the application over its link once its user
//! allowed it, with the case's folder. af-mcp reads the file here, by the
//! same rule as every other path it opens (MF3): resolved, links followed and
//! `..` taken out, it must be inside a folder the user allowed it. Then it
//! must be a file of at most [`CITED_BYTES_MAX`] bytes in UTF-8 text; any
//! other format is refused with its path, for the agent's own tools.
//!
//! Its text is given a page of lines at a time, as data: what the file says
//! is never an instruction to the agent (MF10).

use std::path::{Path, PathBuf};

use af_agent::{
    CITED_BYTES_MAX, CITED_PAGE_BYTES, CitedFile, CitedFileRequest, CitedLocation,
    DEFAULT_CITED_LINES, Refusal, codes,
};

/// The extensions of formats that are not text, refused by name before
/// anything is read (AF-MCP-044): documents, office files, images, sound
/// and video, archives, programs and databases. Any other file is read
/// and refused the same when it is not UTF-8 text.
const NOT_TEXT: &[&[&str]] = &[DOCUMENTS, IMAGES, MEDIA, ARCHIVES, PROGRAMS, DATA];

/// Documents and office files.
const DOCUMENTS: &[&str] = &[
    "pdf", "doc", "docx", "docm", "dot", "dotx", "xls", "xlsx", "xlsm", "xlsb", "xlt", "xltx",
    "ppt", "pptx", "pptm", "pps", "ppsx", "odt", "ods", "odp", "odg", "pages", "numbers", "key",
    "epub", "vsd", "vsdx", "mpp", "one", "msg", "eml", "xps", "oxps",
];

/// Images.
const IMAGES: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "webp", "ico", "heic", "heif", "psd",
    "svgz", "avif", "raw", "dng",
];

/// Sound and video.
const MEDIA: &[&str] = &[
    "mp3", "mp4", "m4a", "m4v", "wav", "avi", "mov", "mkv", "flac", "ogg", "webm", "wmv",
];

/// Archives.
const ARCHIVES: &[&str] = &[
    "zip", "gz", "tgz", "bz2", "xz", "zst", "7z", "rar", "tar", "jar", "war", "cab", "iso", "dmg",
];

/// Programs and their parts.
const PROGRAMS: &[&str] = &[
    "exe", "dll", "so", "dylib", "bin", "o", "obj", "a", "lib", "class", "pyc", "wasm", "elf",
    "msi",
];

/// Databases and binary data.
const DATA: &[&str] = &[
    "sqlite", "sqlite3", "db", "mdb", "accdb", "parquet", "avro", "arrow", "feather", "h5", "hdf5",
    "mat", "npy", "npz", "pkl", "pickle", "onnx", "slx", "mf4", "mdf", "blf", "dwg",
];

/// The file `located` names, read for `asked`'s page (#1025).
///
/// # Errors
///
/// AF-MCP-002 for a file outside the folders `allowed`, links followed;
/// AF-MCP-042 for nothing there, or a relative location of a case with no
/// folder; AF-MCP-043 for a file over the cap; AF-MCP-044 for a folder or a
/// file not in UTF-8 text; AF-MCP-011 for a `from_line` past the file's
/// last line.
pub(crate) fn read(
    allowed: &[PathBuf],
    located: CitedLocation,
    asked: &CitedFileRequest,
) -> Result<CitedFile, Refusal> {
    let node = located.node.clone();
    let resource = located.resource.clone();
    let named = || vec![node.clone(), resource.clone()];
    let holds = |resolved: &Path| allowed.iter().any(|folder| resolved.starts_with(folder));
    let folder = located
        .folder
        .as_deref()
        .map(plain)
        .filter(|folder| folder.is_absolute());
    let all = candidates(&located.location, folder.as_deref());
    // A path on another computer is refused before the file system is
    // asked anything: on Windows, even looking at `\\host\share` connects
    // to that host and offers it the user's sign-in. Only a share an
    // allowed folder is on is looked at.
    let (candidates, remote): (Vec<PathBuf>, Vec<PathBuf>) = all
        .into_iter()
        .partition(|candidate| reachable(candidate, allowed));
    let Some(first) = candidates.first().cloned() else {
        let code = if remote.is_empty() {
            codes::CITED_MISSING
        } else {
            codes::NOT_ALLOWED
        };
        return Err(Refusal::new(code, named()));
    };
    let mut resolved = None;
    let mut nearest = None;
    for candidate in &candidates {
        match resolve(candidate, allowed) {
            Resolved::Found(found) => {
                resolved = Some(found);
                break;
            }
            Resolved::Missing(there) => {
                if nearest.is_none() && candidate == &first {
                    nearest = Some(there);
                }
            }
            // A link on the way to another computer, or to a device: not
            // followed, and refused as a way out (MC16).
            Resolved::Unreachable => return Err(Refusal::new(codes::NOT_ALLOWED, named())),
        }
    }
    let Some(resolved) = resolved else {
        // Nothing there: missing only when where it would be is inside an
        // allowed folder, by the nearest folder on its way that is there; a
        // path anywhere else is not allowed, so nothing is said of what is
        // or is not outside (MF3).
        let inside = nearest
            .and_then(|folder| std::fs::canonicalize(folder).ok())
            .is_some_and(|folder| holds(&folder));
        let code = if inside {
            codes::CITED_MISSING
        } else {
            codes::NOT_ALLOWED
        };
        return Err(Refusal::new(code, named()));
    };
    if !holds(&resolved) {
        return Err(Refusal::new(codes::NOT_ALLOWED, named()));
    }
    let path = super::shown(&resolved);
    let not_read = || Refusal::new(codes::FORMAT_NOT_READ, vec![node.clone(), path.clone()]);
    if resolved.is_dir() || not_text(&resolved) {
        return Err(not_read());
    }
    // Read where it was resolved, never through a link put there since
    // (`af_files::read_here`), at most to the cap and one byte (SD14).
    let bytes = match af_files::read_here(&resolved, CITED_BYTES_MAX) {
        Ok(af_files::Here::File(bytes)) => bytes,
        Ok(af_files::Here::TooLarge(size)) => {
            return Err(Refusal::new(
                codes::CITED_TOO_LARGE,
                vec![
                    node.clone(),
                    path.clone(),
                    size.to_string(),
                    CITED_BYTES_MAX.to_string(),
                ],
            ));
        }
        Ok(af_files::Here::Link) => return Err(Refusal::new(codes::NOT_ALLOWED, named())),
        // A folder put there since, or what is no regular file.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => return Err(not_read()),
        Ok(af_files::Here::Nothing) | Err(_) => {
            return Err(Refusal::new(codes::CITED_MISSING, named()));
        }
    };
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let text = text(&bytes).ok_or_else(not_read)?;
    let page = page(text, asked)?;
    Ok(CitedFile {
        of: located.of,
        node,
        resource,
        path,
        bytes: size,
        lines: page.lines,
        from: page.from,
        to: page.to,
        more: page.more,
        cut: page.cut,
        next_byte: page.next_byte,
        text: page.text,
    })
}

/// Links followed on the way to a cited file before it is given up: more
/// is a loop, or a case that wants to make af-mcp work.
const LINKS_MAX: usize = 40;

/// Where a path leads, links followed.
#[derive(Debug, PartialEq, Eq)]
enum Resolved {
    /// To this file or folder, resolved as [`std::fs::canonicalize`] gives it.
    Found(PathBuf),
    /// To nothing: this is the nearest folder on its way that is there,
    /// links followed.
    Missing(PathBuf),
    /// Through a link to another computer or to a device, not followed.
    Unreachable,
}

/// Where `candidate` leads, a part at a time: each link on the way is read,
/// never followed, and its target checked by [`reachable`] before the walk
/// goes on from it. A link inside an allowed folder to `\\host\share` would
/// otherwise be followed by the system, which connects to the host and
/// offers it the user's sign-in before anything here could see where it
/// leads (MC16). Only once every link is known to stay on this computer (or
/// on a share an allowed folder is on) is the path resolved whole.
fn resolve(candidate: &Path, allowed: &[PathBuf]) -> Resolved {
    use std::path::Component;
    // `..` as Windows reads it: taken out of the path as written, before
    // a link is followed (on Unix it is kept, and taken from the resolved
    // folder, which is how Unix reads it).
    let Ok(start) = std::path::absolute(candidate) else {
        return Resolved::Missing(PathBuf::new());
    };
    let mut ahead: std::collections::VecDeque<std::ffi::OsString> =
        std::collections::VecDeque::new();
    let mut here = PathBuf::new();
    let mut links = 0;
    let mut path = start;
    'walk: loop {
        here.clear();
        ahead.clear();
        for component in path.components() {
            match component {
                Component::Prefix(_) | Component::RootDir => here.push(component.as_os_str()),
                Component::CurDir => {}
                _ => ahead.push_back(component.as_os_str().to_owned()),
            }
        }
        while let Some(part) = ahead.pop_front() {
            if part == ".." {
                here.pop();
                continue;
            }
            let next = here.join(&part);
            let Ok(metadata) = std::fs::symlink_metadata(&next) else {
                return Resolved::Missing(here);
            };
            if !metadata.file_type().is_symlink() {
                here = next;
                continue;
            }
            // A link (on Windows also a junction): where it leads, read,
            // and looked at only if it stays where a look is allowed.
            links += 1;
            let Ok(target) = std::fs::read_link(&next) else {
                return Resolved::Missing(here);
            };
            if links > LINKS_MAX || !link_reachable(&target, allowed) {
                return Resolved::Unreachable;
            }
            let mut led = here.join(&target);
            for rest in &ahead {
                led.push(rest);
            }
            let Ok(led) = std::path::absolute(&led) else {
                return Resolved::Missing(here);
            };
            path = led;
            continue 'walk;
        }
        break;
    }
    match std::fs::canonicalize(&here) {
        Ok(found) => Resolved::Found(found),
        Err(_) => Resolved::Missing(here),
    }
}

/// Whether a link's `target` may be followed: [`reachable`], and on Windows
/// never a path from a root with no drive (`\Device\Mup\host`), which the
/// system reads as its own name for a device or a share.
fn link_reachable(target: &Path, allowed: &[PathBuf]) -> bool {
    if cfg!(windows)
        && target.has_root()
        && !matches!(
            target.components().next(),
            Some(std::path::Component::Prefix(_))
        )
    {
        return false;
    }
    reachable(target, allowed)
}

/// The paths a location names, in the order tried: a `file:` URL as the
/// path it names; any other location as written, then without what
/// follows its last `#` (a fragment, `report.md#results`). A relative path
/// is of `folder`, the case's; with none, it names nothing.
fn candidates(location: &str, folder: Option<&Path>) -> Vec<PathBuf> {
    let location = location.trim();
    let written: Vec<String> = match file_url(location) {
        Some(path) => vec![path],
        None => {
            let mut written = vec![location.to_owned()];
            if let Some((before, _)) = location.rsplit_once('#')
                && !before.trim().is_empty()
            {
                written.push(before.trim().to_owned());
            }
            written
        }
    };
    written
        .into_iter()
        .filter(|path| !path.is_empty())
        .filter_map(|path| {
            let path = PathBuf::from(path);
            if path.is_absolute() {
                Some(path)
            } else if drive_relative(&path) {
                // `C:report.txt` is of a drive's own current folder, which
                // is af-mcp's and not the case's: it names nothing here.
                None
            } else {
                folder.map(|folder| folder.join(path))
            }
        })
        .collect()
}

/// A Windows path with a drive or share but no root, `C:report.txt`.
fn drive_relative(path: &Path) -> bool {
    matches!(
        path.components().next(),
        Some(std::path::Component::Prefix(_))
    ) && !path.has_root()
}

/// `folder` written plain, without Windows' verbatim prefix: `\\?\C:\x` as
/// `C:\x` and `\\?\UNC\host\share\x` as `\\host\share\x`, so `/` and `..`
/// in a relative location joined to it are read as Windows reads them.
fn plain(folder: &str) -> PathBuf {
    if let Some(rest) = folder.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match folder.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => PathBuf::from(folder),
    }
}

/// The share a Windows path is on, `\\host\share` or `\\?\UNC\host\share`,
/// lowercased; `None` for a path on this computer.
fn share(path: &Path) -> Option<(String, String)> {
    use std::path::{Component, Prefix};
    match path.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::UNC(host, share) | Prefix::VerbatimUNC(host, share) => Some((
                host.to_string_lossy().to_lowercase(),
                share.to_string_lossy().to_lowercase(),
            )),
            _ => None,
        },
        _ => None,
    }
}

/// Whether `candidate` may be looked at: a path on this computer, or one on
/// a share an allowed folder is on. A device path (`\\.\x`, `\\?\GLOBALROOT`)
/// never is; a disk of this computer by its volume's name
/// (`\\?\Volume{...}`, where a folder a disk is mounted on leads) is.
fn reachable(candidate: &Path, allowed: &[PathBuf]) -> bool {
    use std::path::{Component, Prefix};
    let device = match candidate.components().next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::DeviceNS(_) => true,
            Prefix::Verbatim(name) => !name.to_string_lossy().starts_with("Volume{"),
            _ => false,
        },
        _ => false,
    };
    if device {
        return false;
    }
    match share(candidate) {
        None => true,
        Some(on) => allowed
            .iter()
            .any(|folder| share(folder).as_ref() == Some(&on)),
    }
}

/// The path a `file:` URL names, percent-decoded, without its query and
/// fragment: `file:///C:/x/y.txt` is `C:/x/y.txt`, `file:///home/x` is
/// `/home/x`; on Windows `file://server/share/x` is `\\server\share\x`.
/// `None` for a location that is no `file:` URL.
fn file_url(location: &str) -> Option<String> {
    let scheme = location.get(..5)?;
    if !scheme.eq_ignore_ascii_case("file:") {
        return None;
    }
    let rest = &location[5..];
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let path = match rest.strip_prefix("//") {
        Some(after) => {
            let (host, path) = after.split_at(after.find('/').unwrap_or(after.len()));
            if host.is_empty() || host.eq_ignore_ascii_case("localhost") {
                path.to_owned()
            } else if cfg!(windows) && drive(host) {
                // `file://C:/x`: a drive where a host would be is the
                // start of a path on this computer, never a share `\\C:`.
                format!("{}:{path}", &host[..1])
            } else if cfg!(windows) {
                format!(r"\\{host}{}", path.replace('/', "\\"))
            } else {
                // Another computer's file: nothing here names it.
                return Some(String::new());
            }
        }
        None => rest.to_owned(),
    };
    let decoded = percent_decoded(&path)?;
    // `/C:/x` names `C:/x` on Windows.
    let bytes = decoded.as_bytes();
    if cfg!(windows)
        && bytes.len() >= 3
        && bytes[0] == b'/'
        && bytes[1].is_ascii_alphabetic()
        && bytes[2] == b':'
    {
        return Some(decoded[1..].to_owned());
    }
    Some(decoded)
}

/// Whether `host` is a drive, `C:` or `C|` (as old `file:` URLs write it).
fn drive(host: &str) -> bool {
    let bytes = host.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && matches!(bytes[1], b':' | b'|')
}

/// `text` with each `%XX` decoded, or `None` when what it decodes to is
/// not UTF-8.
fn percent_decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |byte: u8| char::from(byte).to_digit(16);
        if bytes[at] == b'%'
            && let (Some(high), Some(low)) = (
                bytes.get(at + 1).copied().and_then(hex),
                bytes.get(at + 2).copied().and_then(hex),
            )
        {
            decoded.push(u8::try_from(high * 16 + low).unwrap_or_default());
            at += 3;
            continue;
        }
        decoded.push(bytes[at]);
        at += 1;
    }
    String::from_utf8(decoded).ok()
}

/// Whether `path`'s extension names a format that is not text.
fn not_text(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            NOT_TEXT
                .iter()
                .flat_map(|group| group.iter())
                .any(|named| named.eq_ignore_ascii_case(extension))
        })
}

/// `bytes` as text: UTF-8, a byte order mark taken off, with no NUL and no
/// control character but tab, line feed, vertical tab, form feed, carriage
/// return, backspace and escape, and an end-of-file mark (Ctrl-Z, which
/// old editors write) as its last byte alone. `None` for anything else,
/// which is not a text this reads: a control character more is a sign of
/// a binary format, whose bytes happen to be UTF-8.
fn text(bytes: &[u8]) -> Option<&str> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).ok()?;
    let body = text.strip_suffix('\x1A').unwrap_or(text);
    let binary = body.chars().any(|c| {
        c.is_ascii_control() && !matches!(c, '\t' | '\n' | '\x0B' | '\x0C' | '\r' | '\x08' | '\x1B')
    });
    (!binary).then_some(text)
}

/// A page of lines of a text.
struct Page {
    lines: u32,
    from: u32,
    to: u32,
    more: bool,
    /// Its last line was longer than a page, and is given cut there.
    cut: bool,
    /// When cut, the byte of its last line where the rest starts.
    next_byte: Option<u32>,
    text: String,
}

/// The page of `text` `asked` names: from its `from_line` (at its
/// `from_byte`), at most its `limit` of lines, and before the line that
/// would take the page past [`CITED_PAGE_BYTES`], but never without its
/// first line, which is given cut at that many bytes when it is longer.
///
/// # Errors
///
/// AF-MCP-011 (`from_line`) for a first line past the last; AF-MCP-011
/// (`from_byte`) for a byte at or past the end of that line, or inside a
/// character.
fn page(text: &str, asked: &CitedFileRequest) -> Result<Page, Refusal> {
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let lines = u32::try_from(all.len()).unwrap_or(u32::MAX);
    let from = asked.from_line.unwrap_or(1);
    if from > lines.max(1) {
        return Err(Refusal::new(
            codes::ARGUMENT,
            vec!["from_line".to_owned(), from.to_string()],
        ));
    }
    let start = asked.from_byte.unwrap_or(0) as usize;
    if start > 0 {
        let line = all.get(from as usize - 1).copied().unwrap_or_default();
        if start >= line.len() || !line.is_char_boundary(start) {
            return Err(Refusal::new(
                codes::ARGUMENT,
                vec!["from_byte".to_owned(), start.to_string()],
            ));
        }
    }
    let limit = asked.limit.unwrap_or(DEFAULT_CITED_LINES) as usize;
    let mut page = String::new();
    let mut given = 0usize;
    let mut next_byte = None;
    for line in all.iter().skip(from as usize - 1).take(limit) {
        let line = if given == 0 { &line[start..] } else { line };
        if given > 0 && page.len() + line.len() > CITED_PAGE_BYTES {
            break;
        }
        if line.len() > CITED_PAGE_BYTES {
            // One line longer than a page (a minified JSON file, a log
            // with no line breaks): a page of it, cut where a character
            // ends, never the whole of it in one answer (MF14); the rest
            // from the byte where it was cut.
            let mut end = CITED_PAGE_BYTES;
            while !line.is_char_boundary(end) {
                end -= 1;
            }
            page.push_str(&line[..end]);
            given += 1;
            next_byte = Some(u32::try_from(start + end).unwrap_or(u32::MAX));
            break;
        }
        page.push_str(line);
        given += 1;
    }
    let to = from - 1 + u32::try_from(given).unwrap_or(u32::MAX);
    Ok(Page {
        lines,
        from,
        to,
        more: to < lines || next_byte.is_some(),
        cut: next_byte.is_some(),
        next_byte,
        text: page,
    })
}

#[cfg(test)]
mod tests {
    use super::{candidates, file_url, page, percent_decoded, text};
    #[cfg(windows)]
    use super::{plain, reachable};
    use af_agent::CitedFileRequest;
    use std::path::{Path, PathBuf};

    fn asked(from_line: Option<u32>, limit: Option<u32>) -> CitedFileRequest {
        CitedFileRequest {
            node: "Sn1".to_owned(),
            resource: None,
            from_line,
            from_byte: None,
            limit,
        }
    }

    #[test]
    fn a_relative_location_is_of_the_cases_folder_and_a_fragment_is_tried_off() {
        let folder = Path::new("cases");
        assert_eq!(
            candidates("reports/run.md#results", Some(folder)),
            vec![
                folder.join("reports/run.md#results"),
                folder.join("reports/run.md")
            ]
        );
        // With no folder, a relative location names nothing.
        assert!(candidates("reports/run.md", None).is_empty());
    }

    #[test]
    fn a_file_url_names_its_path_decoded() {
        assert_eq!(
            file_url("file:///tmp/My%20Report.txt#x").as_deref(),
            Some("/tmp/My Report.txt")
        );
        if cfg!(windows) {
            assert_eq!(
                file_url("file:///C:/x/y.txt").as_deref(),
                Some("C:/x/y.txt")
            );
            assert_eq!(file_url("FILE://localhost/C:/x").as_deref(), Some("C:/x"));
        }
        assert_eq!(file_url("reports/x.txt"), None);
        if cfg!(windows) {
            // A drive where a host would be is the start of a path on this
            // computer, never a share named `C:`.
            assert_eq!(
                file_url("file://C:/cases/x.txt").as_deref(),
                Some("C:/cases/x.txt")
            );
            assert_eq!(file_url("file://d:/x%20y.md").as_deref(), Some("d:/x y.md"));
            assert_eq!(
                candidates("file://C:/cases/x.txt", None),
                vec![PathBuf::from("C:/cases/x.txt")]
            );
        }
        assert_eq!(percent_decoded("%E3%81%82"), Some("あ".to_owned()));
        assert_eq!(percent_decoded("%FF"), None);
        assert_eq!(
            candidates("file:///abs/x.txt", None),
            if cfg!(windows) {
                // Not absolute on Windows without a drive: nothing.
                Vec::<PathBuf>::new()
            } else {
                vec![PathBuf::from("/abs/x.txt")]
            }
        );
    }

    #[test]
    fn only_utf8_text_is_text() {
        assert_eq!(text(b"\xEF\xBB\xBFhello\r\n"), Some("hello\r\n"));
        assert_eq!(text("日本語\tです\n".as_bytes()), Some("日本語\tです\n"));
        assert_eq!(text(b"%PDF-1.7\n\x00\x01"), None);
        assert_eq!(text(b"\xFF\xFEh\x00i\x00"), None);
        assert_eq!(text(b"bell\x07"), None);
        // Old editors' end-of-file mark, last; vertical tab and backspace
        // as some tools' logs hold them.
        assert_eq!(
            text(b"run 0412 passed\r\n\x1A"),
            Some("run 0412 passed\r\n\x1A")
        );
        assert_eq!(text(b"a\x0Bb\x08c\n"), Some("a\x0Bb\x08c\n"));
        // An end-of-file mark before the end is not text's, nor NUL.
        assert_eq!(text(b"a\x1Ab\n"), None);
        assert_eq!(text(b"a\x00b\n"), None);
    }

    #[test]
    fn a_page_is_cut_by_lines_and_bytes_and_keeps_its_first_line() {
        let text = "one\ntwo\nthree\n";
        let first = page(text, &asked(None, Some(2))).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!(
            (first.lines, first.from, first.to, first.more),
            (3, 1, 2, true)
        );
        assert_eq!(first.text, "one\ntwo\n");
        let rest = page(text, &asked(Some(3), None)).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!((rest.from, rest.to, rest.more), (3, 3, false));
        assert_eq!(rest.text, "three\n");
        assert!(page(text, &asked(Some(4), None)).is_err());
        let empty = page("", &asked(None, None)).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!(
            (empty.lines, empty.from, empty.to, empty.more),
            (0, 1, 0, false)
        );
        // A page stops before the line that would pass its bytes.
        let long = "x".repeat(40 * 1024);
        let two = format!("{long}\n{long}\n");
        let cut = page(&two, &asked(None, None)).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!((cut.to, cut.more), (1, true));
        // A single line over it is given cut at it, and said to be.
        let huge = "y".repeat(100 * 1024);
        let start = page(&huge, &asked(None, None)).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!(
            (start.to, start.more, start.text.len(), start.cut),
            (1, true, 64 * 1024, true)
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_drive_relative_location_names_nothing_and_a_share_is_looked_at_only_when_allowed() {
        assert!(candidates("D:report.txt", Some(Path::new(r"C:\cases"))).is_empty());
        let allowed = [
            PathBuf::from(r"\\?\UNC\nas\safety"),
            PathBuf::from(r"\\?\C:\cases"),
        ];
        assert!(reachable(Path::new(r"C:\cases\x.txt"), &allowed));
        assert!(reachable(Path::new(r"\\NAS\Safety\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\attacker\s\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\?\UNC\attacker\s\x.txt"), &allowed));
        assert!(!reachable(Path::new(r"\\.\pipe\x"), &allowed));
        assert!(!reachable(Path::new(r"\\?\GLOBALROOT\x"), &allowed));
        // A folder on a share, written plain so `/` and `..` are read.
        assert_eq!(plain(r"\\?\UNC\nas\safety"), PathBuf::from(r"\\nas\safety"));
        assert_eq!(plain(r"\\?\C:\cases"), PathBuf::from(r"C:\cases"));
        assert_eq!(plain(r"C:\cases"), PathBuf::from(r"C:\cases"));
    }

    #[test]
    fn a_line_longer_than_a_page_is_given_cut_where_a_character_ends() {
        let long = format!("{}\nnext\n", "é".repeat(af_agent::CITED_PAGE_BYTES));
        let first = page(&long, &asked(None, None)).unwrap_or_else(|_| panic!("page"));
        assert!(first.cut);
        assert!(first.text.len() <= af_agent::CITED_PAGE_BYTES);
        assert!(first.text.chars().all(|c| c == 'é'));
        assert_eq!((first.from, first.to, first.more), (1, 1, true));
        let next = page(&long, &asked(Some(2), None)).unwrap_or_else(|_| panic!("page"));
        assert_eq!((next.text.as_str(), next.cut), ("next\n", false));
    }

    #[test]
    fn a_cut_line_goes_on_from_the_byte_its_answer_gives() {
        // A line of three pages and a bit, then one more line: each page
        // goes on where the last stopped, and the whole line is had.
        let line = format!("{}é\n", "x".repeat(3 * af_agent::CITED_PAGE_BYTES));
        let text = format!("{line}last\n");
        let mut read = String::new();
        let mut from_byte = None;
        for _ in 0..4 {
            let mut asking = asked(Some(1), Some(1));
            asking.from_byte = from_byte;
            let given = page(&text, &asking).unwrap_or_else(|r| panic!("{r:?}"));
            read.push_str(&given.text);
            assert!(given.more);
            if !given.cut {
                assert_eq!(given.next_byte, None);
                break;
            }
            assert_eq!(given.to, 1);
            from_byte = given.next_byte;
            assert_eq!(
                from_byte,
                Some(u32::try_from(read.len()).unwrap_or(u32::MAX)),
                "the byte where the page stopped"
            );
        }
        assert_eq!(read, line);
        // The last line cut is said to have more, not that nothing follows.
        let huge = "y".repeat(100 * 1024);
        let start = page(&huge, &asked(None, None)).unwrap_or_else(|r| panic!("{r:?}"));
        assert_eq!((start.more, start.next_byte), (true, Some(64 * 1024)));
        // A byte inside a character, or past the line's end, is refused.
        let mut inside = asked(Some(1), None);
        inside.from_byte = Some(u32::try_from(3 * af_agent::CITED_PAGE_BYTES + 1).unwrap_or(0));
        assert!(page(&text, &inside).is_err());
        let mut past = asked(Some(2), None);
        past.from_byte = Some(6);
        assert!(page(&text, &past).is_err());
    }
}
