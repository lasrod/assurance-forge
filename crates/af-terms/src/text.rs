//! How a SACM text reads (T3 and L8 of `docs/standards/sacm-gsn-mapping.md`
//! and `docs/roadmap/milestone-3-terminology.md`): of its values, the one in
//! the interface language; and a value that names a term, read as the term.
//! The GSN view reads a node's statement with these, and the glossary a
//! term's definition.

use sacm::model::{Document, LangString};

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
