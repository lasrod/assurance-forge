//! A text as it is compared (FN6): a copy in which what a reader takes for the
//! same is the same, with the way back to the text itself, which never changes.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

/// A text folded, and where each part of it came from.
#[derive(Clone, Debug, Default)]
pub(crate) struct Folded {
    pub(crate) text: String,
    /// For each piece of the text that was folded as one: where it starts in
    /// `text`, and its bytes in the original. In order.
    pieces: Vec<(usize, Range<usize>)>,
}

impl Folded {
    pub(crate) fn new(original: &str) -> Self {
        let mut folded = Self::default();
        let mut chars = original.char_indices().peekable();
        while let Some((start, first)) = chars.next() {
            let mut end = start + first.len_utf8();
            while let Some(&(at, next)) = chars.peek() {
                if !joins(next) {
                    break;
                }
                end = at + next.len_utf8();
                chars.next();
            }
            folded.push(original, start..end);
        }
        folded
    }

    fn push(&mut self, original: &str, from: Range<usize>) {
        let at = self.text.len();
        // Most of most texts, and the same as below.
        if let [byte] = original.as_bytes()[from.clone()]
            && byte.is_ascii_graphic()
        {
            self.text.push(byte.to_ascii_lowercase().into());
            self.pieces.push((at, from));
            return;
        }
        for c in original[from.clone()].nfkc() {
            // Spaces of every kind are one space, and several are one.
            if c.is_whitespace() {
                if !self.text.ends_with(' ') {
                    self.text.push(' ');
                }
            } else if !is_unseen(c) {
                push_letter(&mut self.text, c);
            }
        }
        if self.text.len() > at {
            self.pieces.push((at, from));
        }
    }

    /// The bytes of the original that `found`, bytes of the folded text, came
    /// from: whole characters, so half of `㎞` is all of it.
    pub(crate) fn original(&self, found: &Range<usize>) -> Range<usize> {
        let first = self.pieces.partition_point(|(at, _)| *at <= found.start);
        let last = self.pieces.partition_point(|(at, _)| *at < found.end);
        let start = first.checked_sub(1).map_or(0, |i| self.pieces[i].1.start);
        let end = last.checked_sub(1).map_or(start, |i| self.pieces[i].1.end);
        start..end.max(start)
    }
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
/// direction and variation selectors.
fn is_unseen(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}'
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
        'ς' => text.push('σ'),
        // A Latin letter without its accents; never a voiced mark, nor the
        // breve that makes й another letter than и.
        '\u{00C0}'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' => {
            let bare = c.nfd().next().unwrap_or(c);
            text.extend(bare.to_lowercase());
        }
        _ => text.extend(c.to_lowercase()),
    }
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
            ("ｾﾝｻｰ", "センサー"),
            ("センサー", "せんさー"),
            ("ｶﾞｽ", "ガス"),
            ("か\u{3099}す", "ガス"),
            ("ＴＲ－１１４", "tr-114"),
            ("TR\u{2011}114", "TR-114"),
            ("Çédille", "cedille"),
            ("e\u{301}tat", "état"),
            ("driver’s", "driver's"),
            ("a\n  b", "a b"),
            ("soft\u{AD}ware", "software"),
            ("\u{1100}\u{1161}", "가"),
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
            ("и", "й"),
            ("1.4", "14"),
        ] {
            assert_ne!(fold(a), fold(b), "{a} and {b}");
        }
    }

    #[test]
    fn a_place_leads_back_to_whole_characters() {
        let text = "約 ５㎞ の ｶﾞｽ 管";
        let folded = Folded::new(text);
        let place = |part: &str| {
            let at = folded
                .text
                .find(part)
                .unwrap_or_else(|| panic!("{part} in {}", folded.text));
            &text[folded.original(&(at..at + part.len()))]
        };
        assert_eq!(place("5"), "５");
        assert_eq!(place("k"), "㎞");
        assert_eq!(place("5km"), "５㎞");
        assert_eq!(place("がす"), "ｶﾞｽ");
    }
}
