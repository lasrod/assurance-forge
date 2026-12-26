//! af-weblink: the web addresses a case's text holds (#1038, the plan in
//! `docs/roadmap/clickable-solutions.md`, CS2 and CS3).
//!
//! A location, a name or a statement is the case's text. Where it holds an
//! `http` or `https` address, that address can be opened. This crate says
//! where ([`candidates`]), by one rule that `ui/src/shared/addresses.ts` follows in
//! TypeScript, both checked against `testdata/links/corpus.json`:
//!
//! - a whole text that starts with `http://` or `https://` and holds no
//!   white space, control, bidi or zero-width character or backslash is one
//!   address, international characters and all;
//! - otherwise each `http://` or `https://` in it, in lower case and not
//!   after an ASCII letter, digit, `+`, `-` or `.`, starts one. It ends at
//!   white space, a control, `<`, `>`, `"`, a backtick or CJK punctuation; its
//!   host may be international, but its path ends at its first character
//!   that is not ASCII, since Japanese prose has no space to end it. Then a
//!   trailing `. , ; : ! ? '` is dropped, and a closing `) ] }` the address
//!   did not open.
//!
//! What is found is a candidate. It opens only if the parser reads it as an
//! address (`href`, with the `check` feature, as DATUM's `externalHref`
//! does in the page): the core finds candidates without a parser, and the
//! page and the desktop shell check each before it is a link or opens.

use std::ops::Range;

/// The longest address that opens, in characters: a longer one is text, as
/// some systems cut a long argument to their opener without saying so.
pub const ADDRESS_MAX: usize = 8192;

/// The schemes that open, as written.
const STARTS: [&str; 2] = ["https://", "http://"];

/// A character no address holds as written, as DATUM's `externalHref`
/// refuses (`REFUSED`): controls (Cc), format characters (Cf, bidi and
/// zero-width among them), separators (Z), the backslash, and the fillers
/// that draw nothing.
pub fn refused(c: char) -> bool {
    let code = u32::from(c);
    matches!(code,
        // Cc
        0x0000..=0x001F | 0x007F..=0x009F
        // Z: Zs, Zl, Zp
        | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000
        // Cf
        | 0x00AD | 0x0600..=0x0605 | 0x061C | 0x06DD | 0x070F | 0x0890..=0x0891 | 0x08E2
        | 0x180E | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F
        | 0xFEFF | 0xFFF9..=0xFFFB | 0x110BD | 0x110CD | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3
        | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F
        // The fillers and variation selectors DATUM names.
        | 0x034F | 0x115F | 0x1160 | 0x180B..=0x180D | 0x180F | 0x3164 | 0xFE00..=0xFE0F | 0xFFA0
    ) || c == '\\'
}

/// Where an address in prose ends: before this character.
fn ends(c: char) -> bool {
    let code = u32::from(c);
    refused(c)
        || matches!(c, '<' | '>' | '"' | '`')
        // CJK symbols and punctuation, with the ideographic space.
        || (0x3000..=0x303F).contains(&code)
        // Full-width punctuation, and the half-width forms' brackets and stops.
        || matches!(code, 0xFF01 | 0xFF08 | 0xFF09 | 0xFF0C | 0xFF0E | 0xFF1A | 0xFF1B | 0xFF1F
            | 0xFF3B | 0xFF3D | 0xFF5B | 0xFF5D | 0xFF5F..=0xFF65)
}

/// Whether the character before an address's start lets it start: not
/// part of a word or a scheme (`xhttps://` is not one).
fn starts_after(before: Option<char>) -> bool {
    !before.is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// The bytes of `text` that are addresses, in text order: each a candidate
/// to check with `href` (or `externalHref` in the page).
pub fn candidates(text: &str) -> Vec<Range<usize>> {
    if STARTS
        .iter()
        .any(|start| text.len() > start.len() && text.starts_with(start))
        && !text.chars().any(refused)
    {
        let mut whole = Vec::new();
        if text.chars().count() <= ADDRESS_MAX {
            whole.push(0..text.len());
        }
        return whole;
    }
    let mut found = Vec::new();
    let mut from = 0;
    // Where each start is next. It is looked for again only once passed: a
    // start the text does not hold would otherwise be looked for in all the
    // rest of it for every address found.
    let mut next = STARTS.map(|start| text.find(start));
    while from < text.len() {
        for (next, start) in next.iter_mut().zip(STARTS) {
            if next.is_some_and(|at| at < from) {
                *next = text[from..].find(start).map(|at| from + at);
            }
        }
        let Some((at, start)) = next
            .iter()
            .zip(STARTS)
            .filter_map(|(next, start)| next.map(|at| (at, start)))
            .min_by_key(|(at, start)| (*at, std::cmp::Reverse(start.len())))
        else {
            break;
        };
        if !starts_after(text[..at].chars().next_back()) {
            from = at + start.len();
            continue;
        }
        let end = scan(text, at + start.len());
        let end = trim(text, at, end);
        if end > at + start.len() && text[at..end].chars().count() <= ADDRESS_MAX {
            found.push(at..end);
        }
        from = end.max(at + start.len());
    }
    found
}

/// Where an address whose host starts at `host` ends: its host may be
/// international, its path, query and fragment only ASCII.
fn scan(text: &str, host: usize) -> usize {
    let mut in_host = true;
    for (offset, c) in text[host..].char_indices() {
        if ends(c) || (!in_host && !c.is_ascii()) {
            return host + offset;
        }
        if matches!(c, '/' | '?' | '#') {
            in_host = false;
        }
    }
    text.len()
}

/// `text[start..end]` without the punctuation that ends a sentence or a
/// bracket the address did not open.
fn trim(text: &str, start: usize, mut end: usize) -> usize {
    // How many of each bracket close and open, counted once: a search
    // of the whole for each bracket dropped takes minutes for many.
    let closed = |open: char, close: char| {
        let shown = &text[start..end];
        (shown.matches(close).count(), shown.matches(open).count())
    };
    let mut brackets = [closed('(', ')'), closed('[', ']'), closed('{', '}')];
    loop {
        let Some(last) = text[start..end].chars().next_back() else {
            return end;
        };
        let bracket = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' => None,
            ')' => Some(0),
            ']' => Some(1),
            '}' => Some(2),
            _ => return end,
        };
        if let Some((close, open)) = bracket.map(|at: usize| &mut brackets[at]) {
            if close <= open {
                return end;
            }
            *close -= 1;
        }
        end -= last.len_utf8();
    }
}

/// The address `text` opens, as DATUM's `externalHref` reads it in the
/// page (http and https), or `None` when it is text: the parser's
/// serialization, with a host that is not ASCII in punycode, so the address
/// shown is the address opened.
#[cfg(feature = "check")]
pub fn href(text: &str) -> Option<String> {
    if text.is_empty() || text.chars().count() > ADDRESS_MAX || text.chars().any(refused) {
        return None;
    }
    let scheme = STARTS
        .iter()
        .find(|start| text.starts_with(*start))
        .map(|start| &start[..start.len() - 3])?;
    let authority = text[scheme.len() + 3..]
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let url = url::Url::parse(text).ok()?;
    if url.scheme() != scheme || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    if url.host_str().is_none_or(str::is_empty) {
        return None;
    }
    Some(url.as_str().to_owned())
}

/// The characters RFC 3986 allows nowhere in an address as written, which
/// a parser writes as they are or percent-encodes, each engine its own way
/// (#1086): Chromium writes the `|` of a path as `%7C`, the url crate and
/// WebKit keep it. Its escape is the same address.
const UNWRITTEN: [char; 10] = [' ', '"', '<', '>', '\\', '^', '`', '{', '|', '}'];

/// Whether `a` and `b` are one address, written by two URL parsers: the
/// same but where one percent-encodes a character RFC 3986 allows nowhere
/// (`UNWRITTEN`) that the other keeps as it is. An escape of any other
/// character is another address: `%2F` is not a `/`, nor `%27` a `'`.
pub fn same_address(a: &str, b: &str) -> bool {
    fn written(address: &str) -> String {
        let mut out = String::with_capacity(address.len());
        for c in address.chars() {
            if UNWRITTEN.contains(&c) {
                // Each is ASCII: one byte, two hexadecimal digits.
                const HEX: &[u8; 16] = b"0123456789ABCDEF";
                let byte = c as u8;
                out.push('%');
                out.push(char::from(HEX[usize::from(byte >> 4)]));
                out.push(char::from(HEX[usize::from(byte & 0xF)]));
            } else {
                out.push(c);
            }
        }
        out
    }
    a == b || written(a) == written(b)
}

/// The addresses `texts` hold, each as [`href`] reads it, in order and once.
#[cfg(feature = "check")]
pub fn addresses<'t>(texts: impl IntoIterator<Item = &'t str>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for text in texts {
        for range in candidates(text) {
            if let Some(address) = href(&text[range])
                && !found.contains(&address)
            {
                found.push(address);
            }
        }
    }
    found
}
