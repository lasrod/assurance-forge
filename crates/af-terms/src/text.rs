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

#[cfg(test)]
mod tests {
    use super::*;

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
