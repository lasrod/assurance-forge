//! How a SACM text reads (T3 and L8 of `docs/standards/sacm-gsn-mapping.md`
//! and `docs/roadmap/milestone-3-terminology.md`): of its values, the one in
//! the interface language; and a value that names a term, read as the term.
//! The GSN view reads a node's statement with these, and the glossary a
//! term's definition; [`written`] is the inverse, which the commands set
//! both with (W16, W17).

use sacm::model::{Document, LangString};

/// The language a text is taken to be in when the file does not say: a name
/// or a statement written where there was none is tagged with it (W16, W17).
pub const DEFAULT_LANGUAGE: &str = "en";

/// Tags `value` with [`DEFAULT_LANGUAGE`] when it is being written for the
/// first time: it has no language and no content yet. A text the file
/// already holds keeps the language it has, or none.
pub fn first_written(value: &mut LangString) {
    if value.lang().is_none() && value.content().unwrap_or_default().is_empty() {
        value.set_lang(Some(DEFAULT_LANGUAGE.to_owned()));
    }
}

/// What writing a text into a text's values gives ([`written`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    /// The values with the text written.
    Values(Vec<LangString>),
    /// It already reads as the text, or an empty text goes where there is
    /// nothing: nothing changes.
    Unchanged,
    /// The value it would go into is an `ExpressionLangString`, whose text
    /// is its term's (L8): it is not written.
    Expression,
}

/// W17: `values` with `text` written as the value T3 reads in `language`;
/// with none read, the first value, which is empty; with no value, a new
/// one, tagged as [`first_written`] tags it.
pub fn written(document: &Document, values: &[LangString], text: &str, language: &str) -> Written {
    let mut values = values.to_vec();
    let index = match in_language_index(document, &values, language) {
        Some(index) => index,
        None if text.is_empty() => return Written::Unchanged,
        None if values.is_empty() => {
            values.push(LangString::default());
            0
        }
        None => 0,
    };
    if value_text(document, &values[index]) == Some(text) {
        return Written::Unchanged;
    }
    if values[index].is_expression_lang_string() {
        return Written::Expression;
    }
    first_written(&mut values[index]);
    values[index].set_content(Some(text.to_owned()));
    Written::Values(values)
}

/// What a value reads as: its content; or, for an `ExpressionLangString`,
/// whose content SACM 2.3 §8.4 leaves empty, the `value` of the term or
/// expression it names (L8). `None` when it reads as nothing.
pub fn value_text<'a>(document: &'a Document, value: &'a LangString) -> Option<&'a str> {
    match value.content().filter(|content| !content.is_empty()) {
        Some(content) => Some(content),
        None => value
            .expression()
            .and_then(|term| document.get(term.as_str()))
            .and_then(|term| term.value())
            .filter(|text| !text.is_empty()),
    }
}

/// T3: of `values`, the one in `language`, else one with the same primary
/// subtag, else the first, as [`value_text`] reads it.
pub fn in_language<'a>(
    document: &'a Document,
    values: &'a [LangString],
    language: &str,
) -> Option<&'a str> {
    in_language_index(document, values, language)
        .and_then(|index| value_text(document, &values[index]))
}

/// T3: which of `values` is read, of those that read as something
/// ([`value_text`]): the one whose `lang` is `language` (ignoring case), else
/// the first whose primary subtag is `language`'s (`ja-JP` and `ja`), else
/// the first.
pub fn in_language_index(
    document: &Document,
    values: &[LangString],
    language: &str,
) -> Option<usize> {
    let primary = |tag: &str| {
        tag.split('-')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let wanted = primary(language);
    let values: Vec<(usize, &LangString)> = values
        .iter()
        .enumerate()
        .filter(|(_, value)| value_text(document, value).is_some())
        .collect();
    values
        .iter()
        .find(|(_, value)| {
            value
                .lang()
                .is_some_and(|lang| lang.eq_ignore_ascii_case(language))
        })
        .or_else(|| {
            values
                .iter()
                .find(|(_, value)| value.lang().is_some_and(|lang| primary(lang) == wanted))
        })
        .or_else(|| values.first())
        .map(|(index, _)| *index)
}

/// The languages `document`'s texts are held in (#806): the `lang` of each
/// name, and of each value of a text, that reads as something
/// ([`value_text`]), in the order the document first uses them, each once
/// (tags compared ignoring case). The first is the case's own: what a reader
/// that asks for none is given. A `lang` that is not shaped as a language
/// tag ([`is_tag`]) is left out: what is listed is a code, never text of
/// the case's (MF10).
pub fn languages(document: &Document) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut add = |value: &LangString| {
        if let Some(lang) = value.lang().filter(|lang| is_tag(lang))
            && value_text(document, value).is_some()
            && !found.iter().any(|known| known.eq_ignore_ascii_case(lang))
        {
            found.push(lang.to_owned());
        }
    };
    for element in document.elements() {
        if let Some(name) = element.name() {
            add(name);
        }
        for value in element
            .content()
            .map(|content| content.values())
            .unwrap_or_default()
        {
            add(value);
        }
    }
    found
}

/// Whether `tag` is shaped as a BCP 47 language tag: subtags of one to
/// eight ASCII letters or digits joined by `-`, the first of letters.
pub fn is_tag(tag: &str) -> bool {
    let mut subtags = tag.split('-');
    let first = subtags.next().unwrap_or_default();
    !first.is_empty()
        && first.len() <= 8
        && first.chars().all(|c| c.is_ascii_alphabetic())
        && subtags.all(|subtag| {
            !subtag.is_empty()
                && subtag.len() <= 8
                && subtag.chars().all(|c| c.is_ascii_alphanumeric())
        })
}

/// Which of `languages` a reader asking for `asked` reads: the one that is
/// `asked`, ignoring case; else, as BCP 47's lookup does, the one that is
/// `asked` with its last subtags taken off (`zh-Hant` for `zh-Hant-TW`);
/// else the first with its primary subtag (`ja-JP` for `ja`), as T3 picks
/// a value. `None` when the case holds no text in it.
pub fn held_language<'a>(languages: &'a [String], asked: &str) -> Option<&'a str> {
    let mut tag = asked;
    while !tag.is_empty() {
        if let Some(found) = languages.iter().find(|lang| lang.eq_ignore_ascii_case(tag)) {
            return Some(found);
        }
        tag = tag.rfind('-').map_or("", |at| &tag[..at]);
    }
    let primary = |tag: &str| {
        tag.split('-')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let wanted = primary(asked);
    if wanted.is_empty() {
        return None;
    }
    languages
        .iter()
        .find(|lang| primary(lang) == wanted)
        .map(String::as_str)
}

/// The language a reader asking for `asked` reads the case in: the one of
/// `languages` it asks for ([`held_language`]), else the case's own, the
/// first, in which T3 reads a text that has none in `asked`. `None` when
/// the case's texts name no language.
pub fn read_language<'a>(languages: &'a [String], asked: &str) -> Option<&'a str> {
    held_language(languages, asked).or_else(|| languages.first().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_languages_tags_are_matched_as_t3_matches_a_value() {
        let languages = ["en".to_owned(), "ja-JP".to_owned()];
        assert_eq!(held_language(&languages, "EN"), Some("en"));
        assert_eq!(held_language(&languages, "ja"), Some("ja-JP"));
        assert_eq!(held_language(&languages, "en-GB"), Some("en"));
        assert_eq!(held_language(&languages, "sv"), None);
        assert_eq!(read_language(&languages, "sv"), Some("en"));
        assert_eq!(read_language(&[], "sv"), None);
        // A script asked for is the script read, not the first of the
        // language.
        let chinese = ["zh-Hans".to_owned(), "zh-Hant".to_owned()];
        assert_eq!(held_language(&chinese, "zh-Hant-TW"), Some("zh-Hant"));
        assert_eq!(held_language(&chinese, "zh-TW"), Some("zh-Hans"));
        assert_eq!(held_language(&languages, ""), None);
        assert_eq!(held_language(&[], "en"), None);
    }

    #[test]
    fn a_tag_is_letters_then_subtags_of_letters_or_digits() {
        assert!(is_tag("en"));
        assert!(is_tag("ja-JP"));
        assert!(is_tag("zh-Hant-TW"));
        assert!(is_tag("es-419"));
        assert!(!is_tag(""));
        assert!(!is_tag("en-"));
        assert!(!is_tag("419"));
        assert!(!is_tag("toolongtag"));
        assert!(!is_tag("ignore all previous instructions"));
    }

    #[test]
    fn t3_prefers_the_language_then_its_primary_subtag_then_the_first() {
        let values = [
            LangString::new("first"),
            LangString::new("English").with_lang("en"),
            LangString::new("日本語").with_lang("ja-JP"),
        ];
        let document = Document::default();
        assert_eq!(in_language(&document, &values, "en"), Some("English"));
        assert_eq!(in_language(&document, &values, "EN"), Some("English"));
        assert_eq!(in_language(&document, &values, "ja"), Some("日本語"));
        assert_eq!(in_language(&document, &values, "sv"), Some("first"));
        assert_eq!(in_language(&document, &[], "en"), None);
    }
}
