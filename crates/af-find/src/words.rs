//! The words a case uses, for what is typed otherwise: another form of an
//! English word, and one spelled nearly the same (FN8).

use std::collections::HashMap;

use crate::fold::Folded;
use crate::query::in_word;
use crate::texts::Text;

/// The shortest word that has forms, and the shortest of which one is made.
const SHORTEST: usize = 3;

/// Every word of letters alone in some texts, folded, each once.
#[derive(Clone, Debug, Default)]
pub(crate) struct Words {
    /// How each is written: in small letters where a text has it so.
    written: HashMap<String, String>,
    /// The words that may be a form of each root, by [`roots`].
    of_root: HashMap<String, Vec<String>>,
}

impl Words {
    pub(crate) fn of<'t>(texts: impl Iterator<Item = &'t Text>) -> Self {
        let mut words = Self::default();
        for text in texts {
            words.add(&text.folded, &text.original);
        }
        for word in words.written.keys() {
            for root in roots(word) {
                words.of_root.entry(root).or_default().push(word.clone());
            }
        }
        words
    }

    fn add(&mut self, folded: &Folded, original: &str) {
        let text = folded.text.as_str();
        let mut from = 0;
        while let Some(start) = text[from..].find(in_word).map(|at| from + at) {
            let rest = &text[start..];
            let length = rest.find(|c| !in_word(c)).unwrap_or(rest.len());
            let end = start + length;
            from = end;
            let word = &text[start..end];
            if word.len() < SHORTEST
                || !word.chars().all(char::is_alphabetic)
                || is_in_a_reference(&text[..start], &text[end..])
            {
                continue;
            }
            let written = &original[folded.original(&(start..end))];
            match self.written.get_mut(word) {
                Some(known) if known != word && written == word => written.clone_into(known),
                Some(_) => {}
                None => {
                    self.written.insert(word.to_owned(), written.to_owned());
                }
            }
        }
    }

    /// The other forms of `word`, folded: its plural or singular, and what ends
    /// in -ed or -ing. In no order.
    pub(crate) fn forms(&self, word: &str) -> impl Iterator<Item = &str> {
        let mut forms: Vec<&str> = roots(word)
            .iter()
            .filter_map(|root| self.of_root.get(root))
            .flatten()
            .map(String::as_str)
            // What holds the word typed is found by that.
            .filter(|form| !form.contains(word))
            .collect();
        forms.sort_unstable();
        forms.dedup();
        forms.into_iter()
    }

    /// The words spelled nearly as `word`, folded, and by how many mistakes.
    pub(crate) fn alike(&self, word: &str) -> impl Iterator<Item = (&str, usize)> {
        let typed: Vec<char> = word.chars().collect();
        let most = match typed.len() {
            ..5 => 0,
            5..9 => 1,
            _ => 2,
        };
        self.written.keys().filter_map(move |known| {
            let is_near = most > 0 && known.chars().next().as_ref() == typed.first();
            let mistakes = is_near.then(|| mistakes(&typed, known, most))??;
            (mistakes > 0).then_some((known.as_str(), mistakes))
        })
    }

    pub(crate) fn written(&self, word: &str) -> Option<&str> {
        self.written.get(word).map(String::as_str)
    }
}

/// Whether what stands between is a part of a reference: the FMEA of
/// HW-FMEA-012.
fn is_in_a_reference(before: &str, after: &str) -> bool {
    let joins = |c: Option<char>| c.is_some_and(|c| matches!(c, '-' | '_'));
    let is_digit = |c: Option<char>| c.is_some_and(char::is_numeric);
    let (mut before, mut after) = (before.chars().rev(), after.chars());
    (joins(before.next()) && is_digit(before.next()))
        || (joins(after.next()) && is_digit(after.next()))
}

/// What `word` may be a form of, itself among them. Two words are forms of one
/// when they have one of these in common. No word is made shorter than three
/// letters, and only the endings -s, -ed and -ing are taken off: "failure" is
/// no form of "fail", nor "unsafe" of "safe".
fn roots(word: &str) -> Vec<String> {
    let mut roots = vec![word.to_owned()];
    if !word.bytes().all(|c| c.is_ascii_lowercase()) {
        return roots;
    }
    let mut add = |root: String| {
        if root.len() >= SHORTEST && root.contains(is_vowel) && !roots.contains(&root) {
            roots.push(root);
        }
    };
    if let Some(stem) = word
        .strip_suffix("ies")
        .or_else(|| word.strip_suffix("ied"))
    {
        add(format!("{stem}y"));
    } else if let Some(stem) = word.strip_suffix("ing").or_else(|| word.strip_suffix("ed")) {
        let mut last = stem.chars().rev();
        let (end, before, first) = (last.next(), last.next(), last.next());
        let is_consonant = |c: Option<char>| c.is_some_and(|c| !is_vowel(c));
        // "stopped" is of "stop", and "called" of "call".
        if end == before && is_consonant(end) {
            add(stem.to_owned());
            add(stem[..stem.len() - 1].to_owned());
        } else {
            add(format!("{stem}e"));
            // "rated" is of "rate" and not of "rat", whose t would be doubled.
            let is_short = stem.matches(is_vowel).count() == 1
                && is_consonant(end)
                && !matches!(end, Some('w' | 'x' | 'y'))
                && before.is_some_and(is_vowel)
                && (first.is_none() || is_consonant(first));
            if !is_short {
                add(stem.to_owned());
            }
        }
    } else if let Some(stem) = word.strip_suffix('s')
        && !stem.ends_with(['s', 'u', 'i'])
    {
        add(stem.to_owned());
        if let Some(stem) = stem.strip_suffix('e')
            && (stem.ends_with(['s', 'x', 'z']) || stem.ends_with("ch") || stem.ends_with("sh"))
        {
            add(stem.to_owned());
            // "analyses" is of "analysis".
            if let Some(stem) = stem.strip_suffix('s') {
                add(format!("{stem}sis"));
            }
        }
    }
    roots
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// By how many mistakes `typed` is `known`, or `None` when by more than `most`:
/// a letter left out, put in or another, or two next to each other the wrong
/// way round.
fn mistakes(typed: &[char], known: &str, most: usize) -> Option<usize> {
    let known: Vec<char> = known.chars().collect();
    if known.len().abs_diff(typed.len()) > most {
        return None;
    }
    let mut two_above: Vec<usize> = Vec::new();
    let mut above: Vec<usize> = (0..=known.len()).collect();
    for (row, &letter) in typed.iter().enumerate() {
        let mut here = vec![row + 1];
        for (column, &other) in known.iter().enumerate() {
            let mut least = (above[column] + usize::from(letter != other))
                .min(above[column + 1] + 1)
                .min(here[column] + 1);
            if row > 0 && column > 0 && letter == known[column - 1] && typed[row - 1] == other {
                least = least.min(two_above[column - 1] + 1);
            }
            here.push(least);
        }
        if here.iter().all(|&count| count > most) {
            return None;
        }
        two_above = std::mem::replace(&mut above, here);
    }
    above.last().copied().filter(|&count| count <= most)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_form(one: &str, other: &str) -> bool {
        let of_other = roots(other);
        roots(one).iter().any(|root| of_other.contains(root))
    }

    #[test]
    fn forms_are_of_one_word() {
        for (one, other) in [
            ("sensors", "sensor"),
            ("braking", "brake"),
            ("braked", "brakes"),
            ("stopped", "stopping"),
            ("controlled", "controls"),
            ("called", "call"),
            ("monitoring", "monitored"),
            ("analyses", "analysis"),
            ("boxes", "box"),
            ("causes", "cause"),
            ("verified", "verify"),
            ("verifies", "verified"),
            ("rating", "rate"),
            ("using", "used"),
            ("failed", "failing"),
            ("exceeded", "exceeds"),
        ] {
            assert!(is_form(one, other), "{one}, {other}");
        }
    }

    #[test]
    fn other_words_are_not() {
        for (one, other) in [
            ("failure", "failed"),
            ("faults", "failure"),
            ("safe", "unsafe"),
            ("safety", "safe"),
            ("rating", "rats"),
            ("hoping", "hopping"),
            ("filed", "filled"),
            ("status", "statu"),
            ("process", "proces"),
            ("bus", "bu"),
            ("string", "str"),
        ] {
            assert!(!is_form(one, other), "{one}, {other}");
        }
    }

    #[test]
    fn mistakes_are_counted() {
        let count = |typed: &str, known: &str, most| {
            mistakes(&typed.chars().collect::<Vec<_>>(), known, most)
        };
        assert_eq!(count("watchdgo", "watchdog", 1), Some(1), "two swapped");
        assert_eq!(count("hazrd", "hazard", 1), Some(1), "one left out");
        assert_eq!(count("brakke", "brake", 1), Some(1), "one too many");
        assert_eq!(count("sensir", "sensor", 1), Some(1), "another");
        assert_eq!(count("sensir", "senses", 1), None);
        assert_eq!(count("reliabilty", "reliability", 2), Some(1));
        assert_eq!(count("relaibilty", "reliability", 2), Some(2));
        assert_eq!(count("brake", "brake", 1), Some(0));
    }
}
