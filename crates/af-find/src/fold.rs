//! A text as it is compared (FN6): a copy in which what a reader takes for the
//! same is the same, with the way back to the text itself, which never changes.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

/// A text folded, and where each part of it came from.
#[derive(Clone, Debug, Default)]
pub(crate) struct Folded {
    pub(crate) text: String,
    /// In order, and none for what folds to nothing.
    pieces: Vec<Piece>,
}

/// A part of the original, and where it starts in the folded text.
#[derive(Clone, Debug)]
struct Piece {
    at: usize,
    from: Range<usize>,
    /// Each byte is one byte of the folded text: most of most texts, so a
    /// text takes a few pieces and not one a character.
    is_even: bool,
}

impl Folded {
    pub(crate) fn new(original: &str) -> Self {
        let mut folded = Self::default();
        let mut chars = original.char_indices().peekable();
        let mut was_raised = false;
        while let Some((start, first)) = chars.next() {
            let mut end = start + first.len_utf8();
            if first.is_whitespace() {
                let mut breaks = is_break(first);
                while let Some((at, space)) = chars.next_if(|(_, c)| c.is_whitespace()) {
                    breaks |= is_break(space);
                    end = at + space.len_utf8();
                }
                // A line broken within a Japanese sentence breaks no word.
                let after = chars.peek().and_then(|(_, c)| c.nfkc().next());
                let before = folded.text.chars().next_back();
                if !(breaks && before.is_some_and(is_japanese) && after.is_some_and(is_japanese)) {
                    folded.push(" ", start..end);
                }
                continue;
            }
            while let Some((at, joined)) = chars.next_if(|(_, c)| joins(*c)) {
                end = at + joined.len_utf8();
            }
            let part = &original[start..end];
            if first.is_ascii() && part.len() == 1 {
                let mut letter = [0; 4];
                folded.push(
                    first.to_ascii_lowercase().encode_utf8(&mut letter),
                    start..end,
                );
            } else {
                let before = folded.text.chars().next_back();
                let mut text = letters(part);
                // 10 to the fifth is not 105, and the s² of m/s² is not S2.
                if is_raised(first) && !was_raised && before.is_some_and(char::is_alphanumeric) {
                    text.insert(0, '^');
                }
                folded.push(&text, start..end);
            }
            was_raised = is_raised(first);
        }
        folded
    }

    fn push(&mut self, folded: &str, from: Range<usize>) {
        if folded.is_empty() {
            return;
        }
        let at = self.text.len();
        self.text.push_str(folded);
        let is_even = folded.len() == from.len() && folded.chars().nth(1).is_none();
        match self.pieces.last_mut() {
            Some(last) if is_even && last.is_even && last.from.end == from.start => {
                last.from.end = from.end;
            }
            _ => self.pieces.push(Piece { at, from, is_even }),
        }
    }

    /// The bytes of the original that `found`, bytes of the folded text, came
    /// from: whole characters, so half of a kilometre sign is all of it.
    pub(crate) fn original(&self, found: &Range<usize>) -> Range<usize> {
        let piece = |count: usize| count.checked_sub(1).map(|index| &self.pieces[index]);
        let first = piece(self.pieces.partition_point(|piece| piece.at <= found.start));
        let last = piece(self.pieces.partition_point(|piece| piece.at < found.end));
        let start = first.map_or(0, |piece| match piece.is_even {
            true => piece.from.start + (found.start - piece.at),
            false => piece.from.start,
        });
        let end = last.map_or(start, |piece| match piece.is_even {
            true => piece.from.start + (found.end - piece.at),
            false => piece.from.end,
        });
        start..end.max(start)
    }
}

fn is_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// A digit, a sign or a letter of an exponent.
fn is_raised(c: char) -> bool {
    matches!(c, '²' | '³' | '¹' | '\u{2070}'..='\u{207F}')
}

/// One character with what belongs to it, folded.
fn letters(part: &str) -> String {
    let mut text = String::new();
    for c in part.nfkc() {
        if c.is_whitespace() {
            text.push(' ');
        } else if matches!(c, '\u{300}'..='\u{36F}') && text.ends_with(is_latin) {
            // An accent for which there is no letter of its own.
        } else if !is_unseen(c) {
            push_letter(&mut text, c);
        }
    }
    text
}

/// `text` with no line broken within a Japanese sentence.
pub(crate) fn join_lines(text: &str) -> String {
    let is_japanese = |c: char| c.nfkc().next().is_some_and(is_japanese);
    let mut joined = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(char::is_whitespace) {
        let (before, space) = rest.split_at(at);
        joined.push_str(before);
        rest = space.trim_start();
        let space = &space[..space.len() - rest.len()];
        let is_within = joined.ends_with(is_japanese) && rest.starts_with(is_japanese);
        if !(is_within && space.contains(is_break)) {
            joined.push_str(space);
        }
    }
    joined + rest
}

/// `text` folded, where the way back is not needed.
pub(crate) fn fold(text: &str) -> String {
    Folded::new(text).text
}

/// Whether `c` belongs to the character before it: an accent, the voiced marks
/// of half-width katakana, and the later parts of a Korean syllable.
fn joins(c: char) -> bool {
    canonical_combining_class(c) != 0
        || matches!(c, '\u{FF9E}' | '\u{FF9F}' | '\u{1160}'..='\u{11FF}')
}

/// What a text can hold and no reader sees: soft hyphens, joiners, marks of
/// direction and variation selectors. The invisible signs of mathematics are
/// not among them: they stand between two numbers.
fn is_unseen(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}'
    )
}

fn push_letter(text: &mut String, c: char) {
    match c {
        // Dashes and quotation marks, which word processors change.
        '\u{2010}'..='\u{2015}' | '\u{2212}' => text.push('-'),
        '\u{2018}' | '\u{2019}' => text.push('\''),
        '\u{201C}' | '\u{201D}' => text.push('"'),
        // Katakana to hiragana.
        '\u{30A1}'..='\u{30F6}' | '\u{30FD}' | '\u{30FE}' => {
            text.extend(char::from_u32(c as u32 - 0x60));
        }
        '\u{3C2}' => text.push('\u{3C3}'),
        // A Latin letter without its accents; never a voiced mark, nor the
        // breve that makes the Cyrillic short i another letter than i.
        '\u{00C0}'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' => {
            let bare = c.nfd().next().unwrap_or(c);
            text.extend(bare.to_lowercase());
        }
        _ => text.extend(c.to_lowercase()),
    }
}

/// Whether `c`, folded, is a Latin letter.
fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, '\u{00C0}'..='\u{024F}')
}

/// Whether `c`, folded, is written with no spaces between words.
pub(crate) fn is_japanese(c: char) -> bool {
    matches!(
        c,
        '\u{3005}'..='\u{3007}' | '\u{3041}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{3FFFF}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_reads_the_same_folds_the_same() {
        for (a, b) in [
            ("\u{FF7E}\u{FF9D}\u{FF7B}\u{FF70}", "センサー"),
            ("センサー", "せんさー"),
            ("\u{FF76}\u{FF9E}\u{FF7D}", "ガス"),
            ("か\u{3099}す", "ガス"),
            ("\u{FF34}\u{FF32}\u{FF0D}\u{FF11}\u{FF11}\u{FF14}", "tr-114"),
            ("TR\u{2011}114", "TR-114"),
            ("Çédille", "cedille"),
            ("e\u{301}tat", "état"),
            ("driver’s", "driver's"),
            ("a\n  b", "a b"),
            ("soft\u{AD}ware", "software"),
            ("単一\n  故障", "単一故障"),
            ("\u{FF7E}\u{FF9D}\n\u{FF7B}\u{FF70}", "センサー"),
            ("q\u{301}uality", "quality"),
            ("\u{1100}\u{1161}", "\u{AC00}"),
        ] {
            assert_eq!(fold(a), fold(b), "{a} and {b}");
        }
    }

    #[test]
    fn what_reads_differently_stays_different() {
        for (a, b) in [
            ("ハ", "バ"),
            ("ハ", "パ"),
            ("サーバ", "サーバー"),
            ("\u{438}", "\u{439}"),
            ("1.4", "14"),
            ("10\u{2075}", "105"),
            ("単一 故障", "単一故障"),
        ] {
            assert_ne!(fold(a), fold(b), "{a} and {b}");
        }
    }

    #[test]
    fn a_place_leads_back_to_whole_characters() {
        let text = "約 \u{FF15}\u{339E} の \u{FF76}\u{FF9E}\u{FF7D} 管";
        let folded = Folded::new(text);
        let place = |part: &str| {
            let at = folded
                .text
                .find(part)
                .unwrap_or_else(|| panic!("{part} in {}", folded.text));
            &text[folded.original(&(at..at + part.len()))]
        };
        assert_eq!(place("5"), "\u{FF15}");
        assert_eq!(place("k"), "\u{339E}");
        assert_eq!(place("5km"), "\u{FF15}\u{339E}");
        assert_eq!(place("がす"), "\u{FF76}\u{FF9E}\u{FF7D}");
    }
}
