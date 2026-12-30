//! How a SACM text reads (T3 and L8 of `docs/standards/sacm-gsn-mapping.md`
//! and `docs/roadmap/milestone-3-terminology.md`): of its values, the one in
//! the interface language, else the English one, else the first (LG5 of
//! `docs/roadmap/languages.md`); and a value that names a term, read as the
//! term. The GSN view reads a node's statement with these, and the glossary
//! a term's definition; [`written`] and [`renamed`] are the inverse, which
//! the commands set texts with in the language chosen (W16, W17; LG1, LG6),
//! and [`EditLanguages`] the two languages a text is written in (LG4).

use sacm::model::{Document, LangString, SacmElement};

use crate::scope;

/// The language a text is taken to be in when the file does not say: a name
/// or a statement written where there was none, with no language chosen
/// (an add, a module's or a category's name), is tagged with it (W16,
/// W17). English, the case's first language (LG3), and the one every other
/// falls back to when read (LG5).
pub const DEFAULT_LANGUAGE: &str = "en";

/// Tags `value` with [`DEFAULT_LANGUAGE`] when it is being written for the
/// first time: it has no language and no content yet. A text the file
/// already holds keeps the language it has, or none.
pub fn first_written(value: &mut LangString) {
    if value.lang().is_none() && value.content().unwrap_or_default().is_empty() {
        value.set_lang(Some(DEFAULT_LANGUAGE.to_owned()));
    }
}

/// A new element's name: `text` without the space around it, tagged with
/// `language`, English for none (W16); none when it is empty. For a package
/// the application names by itself, `language` is the interface's, whose
/// words the name is (#1772).
pub fn new_name(text: &str, language: Option<&str>) -> LangString {
    let text = text.trim();
    if text.is_empty() {
        LangString::default()
    } else {
        LangString::new(text).with_lang(language.unwrap_or(DEFAULT_LANGUAGE))
    }
}

/// The primary subtag of a language tag, in lower case: `ja` of `ja-JP`.
pub fn primary(tag: &str) -> String {
    tag.split('-')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Whether `a` and `b` are one language: tags with the same primary
/// subtag, ignoring case (`ja` and `ja-JP`). An empty tag is no language.
pub fn is_same_language(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && primary(a) == primary(b)
}

/// Whether `tag` is English by its primary subtag: `en`, `en-GB`.
fn is_english(tag: &str) -> bool {
    primary(tag) == DEFAULT_LANGUAGE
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

/// Whether `value` has no language: no `lang`, or an empty one, which
/// names none (#1195).
pub fn is_untagged(value: &LangString) -> bool {
    value.lang().is_none_or(str::is_empty)
}

/// The `lang` of a text in no language at all, which what shows it gives it
/// as `lang=""`: a term's text, read through an `ExpressionLangString` (L8,
/// LG7), which is a `String` (SACM 2.3 §10.9). Not a text with no `lang`,
/// which is read and marked as English (#1307).
pub const NO_LANGUAGE: &str = "";

/// The language `value` is marked in where it is shown as text (WCAG 3.1.2,
/// #1190, #1307): its own tag; `None` for one with no language (no `lang`,
/// or `lang=""`), which is read as English and which the frontend marks
/// English, though nothing is written; [`NO_LANGUAGE`] for an
/// `ExpressionLangString`, whose text is its term's and in no language (L8).
pub fn marked_language(value: &LangString) -> Option<&str> {
    if value.is_expression_lang_string() {
        return Some(NO_LANGUAGE);
    }
    value.lang().filter(|tag| !tag.is_empty())
}

/// #1307: which of `values` is read as English though it has no language
/// (decided by the maintainer on 15 December 2026): with no value tagged
/// English (by primary subtag, whether or not it reads as something), the
/// first with no language ([`is_untagged`]) that reads as something and is
/// not an `ExpressionLangString`, whose text is its term's and in no
/// language (L8). It is shown and edited as the English text, and takes
/// `en` only when it is written ([`written`]); reading it changes nothing.
/// `None` when there is none.
pub fn read_as_english(document: &Document, values: &[LangString]) -> Option<usize> {
    if values
        .iter()
        .any(|value| value.lang().is_some_and(is_english))
    {
        return None;
    }
    values.iter().position(|value| {
        is_untagged(value)
            && !value.is_expression_lang_string()
            && value_text(document, value).is_some()
    })
}

/// LG1: which of `values` a text written in `language` goes into: the one
/// shown in it, that is, of those that read as something, the one whose
/// `lang` is `language` (ignoring case), else the first whose primary
/// subtag is `language`'s (`en-GB` for `en`, though an empty `en` stands
/// beside it: a text written there would hide the one shown, #1772); for
/// English, else the value with no language read as English
/// ([`read_as_english`], #1307). With none, the same of those that read as
/// nothing, else the first that has no `lang` and reads as nothing, a value
/// no text was written into yet (W12). `None` when there is none: a value is
/// then added. A value in another language, or with no `lang` and a text, is
/// never the one for another language: its language is not known to be
/// `language` (LG8).
pub fn written_index(document: &Document, values: &[LangString], language: &str) -> Option<usize> {
    let wanted = primary(language);
    let tagged = |reads: bool| {
        let of = |wanted: &dyn Fn(&str) -> bool| {
            values.iter().position(|value| {
                value.lang().is_some_and(wanted) && value_text(document, value).is_some() == reads
            })
        };
        of(&|lang| lang.eq_ignore_ascii_case(language))
            .or_else(|| of(&|lang| primary(lang) == wanted))
    };
    tagged(true)
        .or_else(|| {
            is_english(language)
                .then(|| read_as_english(document, values))
                .flatten()
        })
        .or_else(|| tagged(false))
        .or_else(|| {
            values.iter().position(|value| {
                value.lang().is_none()
                    && !value.is_expression_lang_string()
                    && value_text(document, value).is_none()
            })
        })
}

/// W17 as LG1 changes it: `values` with `text` written in `language`, into
/// the value [`written_index`] names, which keeps its `lang` (one with none
/// takes `language`: an untagged text read as English is tagged as it is
/// edited, #1307); with none, a new value tagged `language` is added after
/// the others. Every other value is kept as it is.
///
/// An empty `text` deletes the value it empties ([`emptied_index`]), as
/// [`removed`] does (#1307, decided by the maintainer on 15 December 2026): a field cleared leaves no empty
/// `<value lang=".." content=""/>` behind. The values left may then be
/// none, which the caller writes as it writes a text with none.
pub fn written(document: &Document, values: &[LangString], text: &str, language: &str) -> Written {
    let mut values = values.to_vec();
    let index = match written_index(document, &values, language) {
        Some(index) => index,
        None if text.is_empty() => return Written::Unchanged,
        None => {
            values.push(LangString::default());
            values.len() - 1
        }
    };
    let now = value_text(document, &values[index]);
    if now == Some(text) || (text.is_empty() && now.is_none()) {
        return Written::Unchanged;
    }
    if values[index].is_expression_lang_string() {
        return Written::Expression;
    }
    if text.is_empty() {
        values.remove(index);
        return Written::Values(values);
    }
    if is_untagged(&values[index]) {
        values[index].set_lang(Some(language.to_owned()));
    }
    values[index].set_content(Some(text.to_owned()));
    Written::Values(values)
}

/// Which of `values` an emptied text in `language` empties: the one a text
/// is written into ([`written_index`]), when it reads as something. `None`
/// when there is none: an empty value is no text to empty.
pub fn emptied_index(document: &Document, values: &[LangString], language: &str) -> Option<usize> {
    written_index(document, values, language)
        .filter(|&at| value_text(document, &values[at]).is_some())
}

/// Whether there is a text in `language` to empty ([`emptied_index`]).
pub fn held_in(document: &Document, values: &[LangString], language: &str) -> bool {
    emptied_index(document, values, language).is_some()
}

/// Whether a value of `values` other than the one an emptied text in
/// `language` empties ([`emptied_index`]) reads as something: emptying `language`'s
/// value then leaves the text held in another language (LG1).
pub fn held_elsewhere(document: &Document, values: &[LangString], language: &str) -> bool {
    let index = emptied_index(document, values, language);
    values.iter().enumerate().any(|(at, value)| {
        Some(at) != index && value_text(document, value).is_some_and(|text| !text.is_empty())
    })
}

/// #1307: which of `values` a text in `from` is, to re-tag or remove it
/// ([`retagged`], [`removed`]): for a language tag, the one shown in it
/// ([`emptied_index`]: the exact tag, else the first of its
/// primary language, and for English the value with no language read as
/// English); for the empty tag, a value with no language (no `lang`, or
/// `lang=""`) that is not the one read as English, else that one. Only a
/// value that reads as something counts: `None` when there is none.
pub fn held_index(document: &Document, values: &[LangString], from: &str) -> Option<usize> {
    let reads = |at: usize| value_text(document, &values[at]).is_some();
    if from.is_empty() {
        let english = read_as_english(document, values);
        return values
            .iter()
            .enumerate()
            .position(|(at, value)| is_untagged(value) && Some(at) != english && reads(at))
            .or(english);
    }
    emptied_index(document, values, from)
}

/// What a re-tag does when the language it moves a text to holds a text
/// already (#1307, option A of the interaction designer's, decided by the
/// maintainer on 15 December 2026).
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "camelCase")]
pub enum WhenHeld {
    /// Refused (AF-EDIT-135): nothing is replaced unasked.
    #[default]
    Refuse,
    /// The two texts change languages: the one moved takes the target's
    /// language, the one there the language the moved one was in.
    Swap,
    /// The text there is deleted, and the one moved takes its place.
    Replace,
}

/// What re-tagging a value of a text gives ([`retagged`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retagged {
    /// The values with the text re-tagged, each in its place.
    Values(Vec<LangString>),
    /// The values with the text re-tagged in the place of the one it
    /// replaced, and the place the text had before, which holds none of
    /// them: what writes them by position needs it, to move no id onto
    /// another language's text (#1757).
    Replaced(Vec<LangString>, usize),
    /// It is in that language already: nothing changes.
    Unchanged,
    /// No value in the language moved from reads as something.
    NotHeld,
    /// The language moved to holds a text, and it was to be refused.
    TargetHeld,
    /// The value is an `ExpressionLangString`, whose text is its term's and
    /// in no language (L8): it is not given one.
    Expression,
}

/// #1307: `values` with the text in `from` ([`held_index`]) moved to `to`,
/// the language it is now said to be in, as one edit. Where `to` holds no
/// text, the value moved takes `to`, in its place (an empty value tagged
/// `to` is replaced by it, so no language holds two values; beside a text
/// shown in `to`, `en-GB` for `en`, it is kept as every other, #1772); where it holds
/// one, `when_held` says what happens to it ([`WhenHeld`]): replaced, the
/// moved one takes its place; swapped, the one there takes the language the
/// moved one had, its own tag, or `from` for one with none. Every other
/// value is kept, in its place.
pub fn retagged(
    document: &Document,
    values: &[LangString],
    from: &str,
    to: &str,
    when_held: WhenHeld,
) -> Retagged {
    let Some(at) = held_index(document, values, from) else {
        return Retagged::NotHeld;
    };
    if values[at].is_expression_lang_string() {
        return Retagged::Expression;
    }
    let target = written_index(document, values, to);
    if target == Some(at) {
        return Retagged::Unchanged;
    }
    let mut values = values.to_vec();
    let was = values[at]
        .lang()
        .filter(|tag| !tag.is_empty())
        .unwrap_or(from)
        .to_owned();
    values[at].set_lang(Some(to.to_owned()));
    let Some(target) = target else {
        return Retagged::Values(values);
    };
    let held = value_text(document, &values[target]).is_some();
    // A term's text there is not re-tagged by a swap nor deleted by a replace
    // (L8), nor taken for no text where the term is missing (#1772).
    if (!held || when_held != WhenHeld::Refuse) && values[target].is_expression_lang_string() {
        return Retagged::Expression;
    }
    match (held, when_held) {
        (true, WhenHeld::Refuse) => Retagged::TargetHeld,
        (true, WhenHeld::Swap) => {
            values[target].set_lang((!was.is_empty()).then_some(was));
            Retagged::Values(values)
        }
        // The moved one takes the place of the one it replaces, so the
        // order of the languages stays as it was.
        (true, WhenHeld::Replace) | (false, _) => {
            let moved = values.remove(at);
            let target = if target > at { target - 1 } else { target };
            values[target] = moved;
            Retagged::Replaced(values, at)
        }
    }
}

/// #1307: `values` with the text in `from` ([`held_index`]) deleted, the
/// others kept, in their places, with the place the deleted one had. `None`
/// when no value in `from` reads as something. The values left may be none.
pub fn removed(
    document: &Document,
    values: &[LangString],
    from: &str,
) -> Option<(Vec<LangString>, usize)> {
    let at = held_index(document, values, from)?;
    let mut values = values.to_vec();
    values.remove(at);
    Some((values, at))
}

/// W16 as LG6 changes it: `name` with its content replaced by `text`. With
/// a `language` chosen, the name takes it, as a name holds one language
/// (SACM 2.3 §8.3, §8.6: `name` is one `LangString`, whose `lang` is "the
/// language used in the string"): a `lang` with the same primary subtag is
/// kept (`en-GB` written in `en`), any other replaced, and an empty
/// `language` leaves the name with none. The same text with another
/// language chosen re-tags the name: the text and its language are one
/// edit. With none chosen (a module's name), its `lang` is kept, and a
/// name written where there was none is tagged as [`first_written`] tags
/// it. `None` when it is that already. The caller refuses an
/// `ExpressionLangString` first.
pub fn renamed(name: &LangString, text: &str, language: Option<&str>) -> Option<LangString> {
    // An empty text over a name with no content changes nothing, in any
    // language: there is no text to tag.
    if text.is_empty() && name.content().unwrap_or_default().is_empty() {
        return None;
    }
    let mut name = name.clone();
    let same_text = name.content().unwrap_or_default() == text;
    match language {
        None => {
            if same_text {
                return None;
            }
            first_written(&mut name);
        }
        Some(language) => {
            let same_language = match name.lang() {
                Some(lang) => !language.is_empty() && primary(lang) == primary(language),
                None => language.is_empty(),
            };
            if same_text && same_language {
                return None;
            }
            if !same_language {
                name.set_lang((!language.is_empty()).then(|| language.to_owned()));
            }
        }
    }
    name.set_content(Some(text.to_owned()));
    Some(name)
}

/// Whether a name now in `held` (its `lang`, `None` when it has none) may
/// be written in `asked` besides the case's two languages (LG6): the
/// language it has, which the name's choice offers while neither of the
/// two is chosen, its tag or, for a name with none, the empty one.
pub fn is_own_language(held: Option<&str>, asked: &str) -> bool {
    match held {
        Some(lang) => lang.eq_ignore_ascii_case(asked),
        None => asked.is_empty(),
    }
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

/// T3 as LG5 changes it: of `values`, the one in `language`, else one with
/// the same primary subtag, else the English one, else the first, as
/// [`value_text`] reads it.
pub fn in_language<'a>(
    document: &'a Document,
    values: &'a [LangString],
    language: &str,
) -> Option<&'a str> {
    in_language_index(document, values, language)
        .and_then(|index| value_text(document, &values[index]))
}

/// The `lang` of the value [`in_language`] reads of `values`, which what
/// shows the text gives it (WCAG 3.1.2), as [`marked_language`] says:
/// `None` when that value has none, which is read as English (#1307), or
/// none reads as something; [`NO_LANGUAGE`] when it reads as its term's
/// value (an `ExpressionLangString`, L8), which is in no language: a term's
/// `value` is a `String` (SACM 2.3 §10.9), whatever `lang` the value carries.
pub fn in_language_tag<'a>(
    document: &Document,
    values: &'a [LangString],
    language: &str,
) -> Option<&'a str> {
    let value = &values[in_language_index(document, values, language)?];
    if value.is_expression_lang_string() {
        return Some(NO_LANGUAGE);
    }
    value
        .content()
        .filter(|content| !content.is_empty())
        .and(marked_language(value))
}

/// T3: which of `values` is read, of those that read as something
/// ([`value_text`]): the one whose `lang` is `language` (ignoring case), else
/// the first whose primary subtag is `language`'s (`ja-JP` and `ja`), else
/// (LG5) the first in English (`en`, or a tag whose primary subtag is
/// `en`), else the one with no language read as English
/// ([`read_as_english`], #1307), else the first, with or without a `lang`.
pub fn in_language_index(
    document: &Document,
    values: &[LangString],
    language: &str,
) -> Option<usize> {
    let wanted = primary(language);
    let all = values;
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
        .or_else(|| {
            values
                .iter()
                .find(|(_, value)| value.lang().is_some_and(is_english))
        })
        .map(|(index, _)| *index)
        .or_else(|| read_as_english(document, all))
        .or_else(|| values.first().map(|(index, _)| *index))
}

/// AF-EDIT-127: a text asked to be written in a language that is neither
/// of the two a case's texts are written in ([`EditLanguages`], LG7). The
/// language asked is its first argument, the two follow.
pub const LANGUAGE_NOT_EDITED: &str = "AF-EDIT-127";

/// The two languages a case's texts are written in (LG2, LG4 of
/// `docs/roadmap/languages.md`): English, and a second language read from
/// the file, with nothing stored. Every other language the file holds is
/// kept, and read, but not written. Only the case's own texts count, not
/// those inside a pattern's copy in it, nor the names of packages
/// ([`own_languages`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditLanguages {
    /// English: the first English tag the case's texts are held in
    /// (`en-GB` in a case written so), else `en`.
    pub english: String,
    /// The second language: the language other than English the texts are
    /// held in, a language being its primary subtag (`ja` and `ja-JP` one,
    /// by the tag used first); of several, the interface language when the
    /// texts hold it, else the one most texts are held in, the first used
    /// on a tie; when
    /// they hold none, the interface language if it is not English. `None`
    /// when a case held in English alone is shown in English.
    pub second: Option<String>,
    /// The other languages the texts are held in, in the order the file
    /// first uses them: kept and read, never written (LG2).
    pub others: Vec<String>,
}

impl EditLanguages {
    /// The two languages of `document`, shown in the interface language
    /// `interface` (LG4).
    pub fn of(document: &Document, interface: &str) -> Self {
        let held = own_languages(document);
        let english = held
            .iter()
            .find(|lang| is_english(lang))
            .cloned()
            .unwrap_or_else(|| DEFAULT_LANGUAGE.to_owned());
        let foreign: Vec<String> = held.into_iter().filter(|lang| !is_english(lang)).collect();
        // One language to each primary subtag, as it is written in
        // (`written_in`): `ja` and `ja-JP` are one, by the tag used first.
        let mut known = std::collections::HashSet::new();
        let candidates: Vec<String> = foreign
            .iter()
            .filter(|lang| known.insert(primary(lang)))
            .cloned()
            .collect();
        let second = match candidates.as_slice() {
            [] => (is_tag(interface) && !is_english(interface)).then(|| interface.to_owned()),
            [only] => Some(only.clone()),
            several => {
                let counts = own_counts(document);
                let held_interface = if is_english(interface) {
                    None
                } else {
                    held_language(several, interface)
                };
                held_interface.map(str::to_owned).or_else(|| {
                    // The most texts; on a tie the first used, as
                    // `max_by_key` keeps the last of equals.
                    several
                        .iter()
                        .rev()
                        .max_by_key(|lang| counts.get(&primary(lang)).copied())
                        .cloned()
                })
            }
        };
        let others = foreign
            .into_iter()
            .filter(|lang| {
                second
                    .as_deref()
                    .is_none_or(|second| primary(second) != primary(lang))
            })
            .collect();
        Self {
            english,
            second,
            others,
        }
    }

    /// Which of the two a text asked to be written in `asked` is written
    /// in: the one that is `asked`, ignoring case, else the one with its
    /// primary subtag (`ja-JP` asks for `ja`). `None` when it is neither
    /// (AF-EDIT-127).
    pub fn written_in(&self, asked: &str) -> Option<&str> {
        let two: Vec<&str> = std::iter::once(self.english.as_str())
            .chain(self.second.as_deref())
            .collect();
        two.iter()
            .find(|lang| lang.eq_ignore_ascii_case(asked))
            .or_else(|| two.iter().find(|lang| primary(lang) == primary(asked)))
            .copied()
            .filter(|_| is_tag(asked))
    }

    /// Whether texts tagged `asked` would be read only beside the two
    /// (LG2): `document`'s own texts hold a language other than English
    /// already ([`own_languages`]), and `asked` is neither English nor its
    /// second, by primary subtag. While they hold none, any language may
    /// become its second (LG4).
    pub fn is_third(&self, document: &Document, asked: &str) -> bool {
        self.written_in(asked).is_none()
            && own_languages(document).iter().any(|lang| !is_english(lang))
    }

    /// The values of a pattern's text `values`, of `document`, that a use
    /// builds in the case written in these two (#1222; W81 of
    /// `docs/standards/sacm-gsn-mapping.md`): those in one of the two, by
    /// primary subtag, and those in no known language (LG8: no `lang`, or
    /// one that is no language tag, [`is_tag`]), in their order. `None`
    /// when the text is built as it is: it holds no value in another
    /// language, or nothing that reads as something would be left of it,
    /// since no text is emptied.
    pub fn built(&self, document: &Document, values: &[LangString]) -> Option<Vec<LangString>> {
        let kept: Vec<LangString> = values
            .iter()
            .filter(|value| {
                value
                    .lang()
                    .is_none_or(|lang| !is_tag(lang) || self.written_in(lang).is_some())
            })
            .cloned()
            .collect();
        let reads = kept
            .iter()
            .any(|value| value_text(document, value).is_some());
        (reads && kept.len() < values.len()).then_some(kept)
    }

    /// [`Self::written_in`] for a name, which may also be written in the
    /// language it has now, `held` (its `lang`, `None` for none), as the
    /// name's choice offers it while neither of the two is chosen (LG6):
    /// the language the name is written in, an empty one for none, or
    /// `None` when it is none of these (AF-EDIT-127).
    pub fn name_written_in(&self, held: Option<&str>, asked: &str) -> Option<String> {
        if is_own_language(held, asked) {
            return Some(asked.to_owned());
        }
        self.written_in(asked).map(str::to_owned)
    }
}

/// AF-EDIT-132: a second language chosen for a case (#1322), or English
/// alone, while the case's own texts hold another language besides
/// English, which is then its second (LG4). Its first argument is that
/// language, the second how many of the case's own texts hold it.
pub const SECOND_HELD: &str = "AF-EDIT-132";

/// AF-EDIT-133: the language chosen as a case's second (#1322) is English,
/// its first (LG3).
pub const SECOND_IS_ENGLISH: &str = "AF-EDIT-133";

/// The second language a person chose for the case open, for the session
/// (#1322): never stored in the file, which holds a language only once a
/// text is written in it. A choice wins over the interface language, which
/// LG4 otherwise takes while the case's own texts hold none but English;
/// what the texts hold wins over both.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SecondChoice {
    /// Nothing chosen: LG4 as it is.
    #[default]
    Unchosen,
    /// English alone, whatever the interface language.
    EnglishOnly,
    /// This language, a well-formed tag that is not English.
    Language(String),
}

impl SecondChoice {
    /// The language LG4 falls back to while the texts hold none but
    /// English: the one chosen, English for English alone (no second), or
    /// the interface language `interface` with nothing chosen.
    pub fn fallback<'a>(&'a self, interface: &'a str) -> &'a str {
        match self {
            Self::Unchosen => interface,
            Self::EnglishOnly => DEFAULT_LANGUAGE,
            Self::Language(tag) => tag,
        }
    }
}

/// Where a case's second language is read from (#1322).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecondFrom {
    /// The case's own texts hold it (LG4).
    File,
    /// The person chose it, or English alone, for the session.
    Chosen,
    /// The interface language, with nothing chosen and the texts holding
    /// none but English (LG4).
    Interface,
}

impl EditLanguages {
    /// [`Self::of`] with the session's `choice`, which LG4 falls back to in
    /// place of the interface language (#1322).
    pub fn chosen(document: &Document, interface: &str, choice: &SecondChoice) -> Self {
        Self::of(document, choice.fallback(interface))
    }

    /// The language `document`'s texts are read in as it opens in the
    /// interface language `interface`, until the person chooses (#1454,
    /// #1690): the interface's where the file's own texts hold it, or where
    /// the case is `new` and holds none yet; else English. A second language
    /// that is there only because of the interface has no text in the file,
    /// and every field would look empty.
    pub fn start(document: &Document, interface: &str, new: bool) -> String {
        let two = Self::of(document, interface);
        match two.second {
            Some(second)
                if primary(&second) == primary(interface)
                    && (new || own_languages(document).iter().any(|lang| !is_english(lang))) =>
            {
                second
            }
            _ => two.english,
        }
    }
}

/// Where `document`'s second language is read from, shown in `interface`
/// with `choice` (#1322): `None` when nothing is chosen and it has none.
pub fn second_from(
    document: &Document,
    interface: &str,
    choice: &SecondChoice,
) -> Option<SecondFrom> {
    if held_second(document, choice.fallback(interface)).is_some() {
        Some(SecondFrom::File)
    } else if *choice != SecondChoice::Unchosen {
        Some(SecondFrom::Chosen)
    } else {
        EditLanguages::of(document, interface)
            .second
            .map(|_| SecondFrom::Interface)
    }
}

/// The second language `document`'s own texts hold, as LG4 reads it in
/// `interface`, and how many of its own texts are held in it (a name, or a
/// value of a text, that reads as something, by primary subtag). `None`
/// when they hold none but English.
pub fn held_second(document: &Document, interface: &str) -> Option<(String, usize)> {
    if !own_languages(document).iter().any(|lang| !is_english(lang)) {
        return None;
    }
    let second = EditLanguages::of(document, interface).second?;
    let count = own_counts(document)
        .get(&primary(&second))
        .copied()
        .unwrap_or(0);
    Some((second, count))
}

/// Why `choice` cannot be made for `document` shown in `interface` with
/// `chosen`, the choice made now (#1322): the code, and its arguments. A
/// language must be a well-formed tag ([`is_well_formed_tag`]; the
/// caller's AF-EDIT-128) and not English ([`SECOND_IS_ENGLISH`]); English
/// alone, or a language, cannot be chosen while the case's own texts hold
/// a second language that is another ([`SECOND_HELD`]): the one shown now,
/// so a file that holds several keeps the one it is written in, and
/// another it holds is not made the second by a choice. Choosing the
/// language they hold, or taking the choice back, is never refused.
pub fn choice_refused(
    document: &Document,
    interface: &str,
    chosen: &SecondChoice,
    choice: &SecondChoice,
) -> Option<(&'static str, Vec<String>)> {
    if let SecondChoice::Language(tag) = choice
        && is_english(tag)
    {
        return Some((SECOND_IS_ENGLISH, vec![tag.clone()]));
    }
    let (held, count) = held_second(document, chosen.fallback(interface))?;
    let same = match choice {
        SecondChoice::Unchosen => true,
        SecondChoice::EnglishOnly => false,
        SecondChoice::Language(tag) => primary(tag) == primary(&held),
    };
    (!same).then(|| (SECOND_HELD, vec![held, count.to_string()]))
}

/// The languages `document`'s texts are held in (#806): the `lang` of each
/// name, and of each value of a text, that reads as something
/// ([`value_text`]), in the order the document first uses them, each once
/// (tags compared ignoring case). A `lang` that is not shaped as a language
/// tag ([`is_tag`]) is left out: what is listed is a code, never text of
/// the case's (MF10).
///
/// These are the languages the file can be **read** in, so the texts inside
/// a pattern's copy count (TP14): its diagram is shown too. The languages
/// the case is **written** in leave them out, and the names of packages:
/// [`own_languages`].
pub fn languages(document: &Document) -> Vec<String> {
    distinct(document.elements().flat_map(|each| tags(document, each)))
}

/// [`languages`] without the texts inside a pattern's copy in a case (TP14):
/// the languages the case's own texts are held in, which its two languages
/// ([`EditLanguages`], LG4) are read from (#1222). The copy is the
/// pattern's, and nothing in it is edited or tagged, so a Japanese text in
/// it does not make Japanese the case's second language. The first is the
/// one a reader that asks for none is given (MF22). In a pattern file
/// every text counts: the whole file is the pattern.
///
/// The name of a package does not count (#1772): the application gives some
/// in the interface's language, which says nothing of what the case is
/// written in.
pub fn own_languages(document: &Document) -> Vec<String> {
    distinct(own_tags(document))
}

/// The language tags of `document`'s own texts, those [`own_languages`]
/// counts, one for each text.
fn own_tags(document: &Document) -> impl Iterator<Item = &str> {
    own_elements(document).flat_map(|each| {
        let name = each.name().filter(|_| !each.kind().is_package());
        tags_of(document, name, each)
    })
}

/// The elements of `document` that no pattern's copy in it holds
/// ([`scope::pattern_package_of`]); all of them in a pattern file.
fn own_elements(document: &Document) -> impl Iterator<Item = SacmElement<'_>> {
    // Looked for once: most cases hold no copy, and need no walk up from
    // each element.
    let copies = !scope::pattern_packages(document).is_empty();
    document
        .elements()
        .filter(move |each| !copies || scope::pattern_package_of(document, *each).is_none())
}

/// The language tag of `element`'s name, and of each value of its text and
/// of its location (#1438), that has one ([`is_tag`]) and reads as something.
fn tags<'d>(document: &'d Document, element: SacmElement<'d>) -> impl Iterator<Item = &'d str> {
    tags_of(document, element.name(), element)
}

/// [`tags`], with `name` for the element's name.
fn tags_of<'d>(
    document: &'d Document,
    name: Option<&'d LangString>,
    element: SacmElement<'d>,
) -> impl Iterator<Item = &'d str> {
    let content = element
        .content()
        .map(|content| content.values())
        .unwrap_or_default();
    let location = element
        .location()
        .map(|location| location.values())
        .unwrap_or_default();
    name.into_iter()
        .chain(content)
        .chain(location)
        .filter(|value| value_text(document, value).is_some())
        .filter_map(LangString::lang)
        .filter(|lang| is_tag(lang))
}

/// Each of `tags` once, ignoring case, as it is first written.
fn distinct<'d>(tags: impl Iterator<Item = &'d str>) -> Vec<String> {
    let mut known = std::collections::HashSet::new();
    tags.filter(|tag| known.insert(tag.to_ascii_lowercase()))
        .map(str::to_owned)
        .collect()
}

/// How many texts of its own `document` holds in each language, by its
/// primary subtag (`ja` for `ja` and `ja-JP`): each name, and each value of
/// a text, that reads as something, as [`own_languages`] finds them, so not
/// the name of a package.
fn own_counts(document: &Document) -> std::collections::HashMap<String, usize> {
    let mut counts = std::collections::HashMap::new();
    for tag in own_tags(document) {
        *counts.entry(primary(tag)).or_insert(0) += 1;
    }
    counts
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

/// Whether `tag` is a well-formed BCP 47 language tag (RFC 5646 §2.1):
/// a language of two to eight letters (with up to three extended
/// subtags after two or three), then a script, a region, variants,
/// extensions and a private use part, each in its place; or a private use
/// tag (`x-…`) or an irregular one (`i-…`) alone. Stricter than
/// [`is_tag`], which is the shape `xs:language` allows: `d`, `de-` and
/// `de-D` are refused, which no reader would take for a language.
pub fn is_well_formed_tag(tag: &str) -> bool {
    if !is_tag(tag) {
        return false;
    }
    let subtags: Vec<&str> = tag.split('-').collect();
    let alpha = |s: &str, from: usize, to: usize| {
        (from..=to).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphabetic())
    };
    let alnum = |s: &str, from: usize, to: usize| {
        (from..=to).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric())
    };
    let first = subtags[0];
    if first.eq_ignore_ascii_case("x") || first.eq_ignore_ascii_case("i") {
        return subtags.len() > 1 && subtags[1..].iter().all(|s| alnum(s, 1, 8));
    }
    if !alpha(first, 2, 8) {
        return false;
    }
    let mut at = 1;
    // Extended language subtags, after a language of two or three letters.
    if first.len() <= 3 {
        let mut extended = 0;
        while at < subtags.len() && extended < 3 && alpha(subtags[at], 3, 3) {
            at += 1;
            extended += 1;
        }
    }
    if at < subtags.len() && alpha(subtags[at], 4, 4) {
        at += 1; // script
    }
    if at < subtags.len()
        && (alpha(subtags[at], 2, 2)
            || (subtags[at].len() == 3 && subtags[at].chars().all(|c| c.is_ascii_digit())))
    {
        at += 1; // region
    }
    while at < subtags.len() {
        let s = subtags[at];
        let variant = alnum(s, 5, 8)
            || (s.len() == 4 && s.starts_with(|c: char| c.is_ascii_digit()) && alnum(s, 4, 4));
        if !variant {
            break;
        }
        at += 1;
    }
    // Extensions: a singleton other than x, then subtags of two to eight.
    while at < subtags.len() && subtags[at].len() == 1 && !subtags[at].eq_ignore_ascii_case("x") {
        at += 1;
        let start = at;
        while at < subtags.len() && alnum(subtags[at], 2, 8) {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    if at < subtags.len() && subtags[at].eq_ignore_ascii_case("x") {
        at += 1;
        let start = at;
        while at < subtags.len() && alnum(subtags[at], 1, 8) {
            at += 1;
        }
        if at == start {
            return false;
        }
    }
    at == subtags.len()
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
/// `languages`, those the file can be read in ([`languages`]), it asks for
/// ([`held_language`]), else the case's own, the first of `own`
/// ([`own_languages`]), never one only a pattern's copy holds (#1222).
/// `None` when the case's own texts name no language.
pub fn read_language<'a>(
    languages: &'a [String],
    own: &'a [String],
    asked: &str,
) -> Option<&'a str> {
    held_language(languages, asked).or_else(|| own.first().map(String::as_str))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values from `(lang, content)` pairs; `None` for no `lang`.
    fn values(pairs: &[(Option<&str>, &str)]) -> Vec<LangString> {
        pairs
            .iter()
            .map(|(lang, content)| match lang {
                Some(lang) => LangString::new(*content).with_lang(*lang),
                None => LangString::new(*content),
            })
            .collect()
    }

    /// The `(lang, content)` pairs of `values`, to compare.
    fn pairs(values: &[LangString]) -> Vec<(Option<String>, String)> {
        values
            .iter()
            .map(|value| {
                (
                    value.lang().map(str::to_owned),
                    value.content().unwrap_or_default().to_owned(),
                )
            })
            .collect()
    }

    fn of(pairs: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
        pairs
            .iter()
            .map(|(lang, content)| (lang.map(str::to_owned), (*content).to_owned()))
            .collect()
    }

    fn retag(
        held: &[(Option<&str>, &str)],
        from: &str,
        to: &str,
        when: WhenHeld,
    ) -> Option<Vec<(Option<String>, String)>> {
        match retagged(&Document::default(), &values(held), from, to, when) {
            Retagged::Values(values) | Retagged::Replaced(values, _) => Some(pairs(&values)),
            _ => None,
        }
    }

    #[test]
    fn a_cleared_value_is_deleted_not_left_empty() {
        // #1307: clearing a field deletes its value; no empty value is left.
        let document = Document::default();
        let held = values(&[(Some("en"), "Safe"), (Some("de"), "Sicher")]);
        let Written::Values(after) = written(&document, &held, "", "en") else {
            panic!("cleared");
        };
        assert_eq!(pairs(&after), of(&[(Some("de"), "Sicher")]));
        // The last one cleared leaves none.
        let held = values(&[(Some("de"), "Sicher")]);
        let Written::Values(after) = written(&document, &held, "", "de") else {
            panic!("cleared");
        };
        assert!(after.is_empty());
        // An untagged text read as English is the English field's: cleared there, it goes.
        let held = values(&[(None, "Safe"), (Some("de"), "Sicher")]);
        let Written::Values(after) = written(&document, &held, "", "en") else {
            panic!("cleared");
        };
        assert_eq!(pairs(&after), of(&[(Some("de"), "Sicher")]));
        // Nothing in the language: nothing changes.
        assert_eq!(
            written(&document, &values(&[(Some("de"), "Sicher")]), "", "en"),
            Written::Unchanged
        );
    }

    #[test]
    fn a_text_moves_to_a_language_that_holds_none() {
        // Move to German: the English text takes `de`, in its place.
        assert_eq!(
            retag(&[(Some("en"), "Sicher")], "en", "de", WhenHeld::Refuse),
            Some(of(&[(Some("de"), "Sicher")]))
        );
        // An untagged text read as English moves as the English one.
        assert_eq!(
            retag(&[(None, "Sicher")], "en", "de", WhenHeld::Refuse),
            Some(of(&[(Some("de"), "Sicher")]))
        );
        // An empty value in the target goes with the move: no language holds two values.
        assert_eq!(
            retag(
                &[(Some("en"), "Sicher"), (Some("de"), "")],
                "en",
                "de",
                WhenHeld::Refuse
            ),
            Some(of(&[(Some("de"), "Sicher")]))
        );
        // Already in it, nothing changes; a language not held, nothing to move.
        let held = values(&[(Some("en"), "Safe")]);
        let document = Document::default();
        assert_eq!(
            retagged(&document, &held, "en", "en", WhenHeld::Refuse),
            Retagged::Unchanged
        );
        assert_eq!(
            retagged(&document, &held, "de", "en", WhenHeld::Refuse),
            Retagged::NotHeld
        );
    }

    #[test]
    fn a_text_moved_to_a_language_held_is_refused_swapped_or_replaces_it() {
        let held = [(Some("en"), "Sicher"), (Some("de"), "Safe")];
        let document = Document::default();
        assert_eq!(
            retagged(&document, &values(&held), "en", "de", WhenHeld::Refuse),
            Retagged::TargetHeld
        );
        assert_eq!(
            retag(&held, "en", "de", WhenHeld::Swap),
            Some(of(&[(Some("de"), "Sicher"), (Some("en"), "Safe")]))
        );
        assert_eq!(
            retag(&held, "en", "de", WhenHeld::Replace),
            Some(of(&[(Some("de"), "Sicher")]))
        );
        // A swap gives the other the moved one's own tag; an untagged one moved as English gives `en`.
        assert_eq!(
            retag(
                &[(Some("en-GB"), "Sicher"), (Some("de"), "Safe")],
                "en",
                "de",
                WhenHeld::Swap
            ),
            Some(of(&[(Some("de"), "Sicher"), (Some("en-GB"), "Safe")]))
        );
        assert_eq!(
            retag(
                &[(None, "Sicher"), (Some("de"), "Safe")],
                "en",
                "de",
                WhenHeld::Swap
            ),
            Some(of(&[(Some("de"), "Sicher"), (Some("en"), "Safe")]))
        );
    }

    #[test]
    fn a_row_in_another_language_or_none_is_made_the_english_or_second_text() {
        let held = [
            (Some("en"), "Safe"),
            (Some("de"), "Sicher"),
            (Some("fr"), "Sûr"),
            (None, "Safe enough"),
        ];
        // The French row made the German text, replacing it.
        assert_eq!(
            retag(&held, "fr", "de", WhenHeld::Replace),
            Some(of(&[
                (Some("en"), "Safe"),
                (Some("de"), "Sûr"),
                (None, "Safe enough")
            ]))
        );
        // The row in no language made the English text.
        assert_eq!(
            retag(&held, "", "en", WhenHeld::Replace),
            Some(of(&[
                (Some("en"), "Safe enough"),
                (Some("de"), "Sicher"),
                (Some("fr"), "Sûr")
            ]))
        );
        // A second untagged value, beside the one read as English, is the row in no language.
        let held = [(None, "Safe"), (None, "Safe enough")];
        assert_eq!(
            retag(&held, "", "de", WhenHeld::Refuse),
            Some(of(&[(None, "Safe"), (Some("de"), "Safe enough")]))
        );
        assert_eq!(
            retag(&held, "", "en", WhenHeld::Replace),
            Some(of(&[(Some("en"), "Safe enough")]))
        );
        // The one untagged value, read as English, is the one in no language too.
        assert_eq!(
            retag(&[(None, "Safe")], "", "de", WhenHeld::Refuse),
            Some(of(&[(Some("de"), "Safe")]))
        );
    }

    #[test]
    fn a_text_in_one_language_is_removed_and_the_others_kept() {
        let document = Document::default();
        let held = values(&[
            (Some("en"), "Safe"),
            (Some("fr"), "Sûr"),
            (None, "Safe enough"),
        ]);
        let left = |from: &str| removed(&document, &held, from).map(|(values, _)| pairs(&values));
        assert_eq!(
            left("fr"),
            Some(of(&[(Some("en"), "Safe"), (None, "Safe enough")]))
        );
        assert_eq!(
            left(""),
            Some(of(&[(Some("en"), "Safe"), (Some("fr"), "Sûr")]))
        );
        assert_eq!(
            left("en"),
            Some(of(&[(Some("fr"), "Sûr"), (None, "Safe enough")]))
        );
        assert_eq!(left("de"), None);
        // An empty value is no text to remove.
        assert_eq!(removed(&document, &values(&[(Some("de"), "")]), "de"), None);
    }

    #[test]
    fn a_languages_tags_are_matched_as_t3_matches_a_value() {
        let languages = ["en".to_owned(), "ja-JP".to_owned()];
        assert_eq!(held_language(&languages, "EN"), Some("en"));
        assert_eq!(held_language(&languages, "ja"), Some("ja-JP"));
        assert_eq!(held_language(&languages, "en-GB"), Some("en"));
        assert_eq!(held_language(&languages, "sv"), None);
        assert_eq!(read_language(&languages, &languages, "sv"), Some("en"));
        assert_eq!(read_language(&[], &[], "sv"), None);
        // What only a pattern's copy holds is read when asked, never as
        // the case's own.
        assert_eq!(read_language(&languages, &[], "ja"), Some("ja-JP"));
        assert_eq!(read_language(&languages, &[], "sv"), None);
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
    fn a_well_formed_tag_has_each_part_in_its_place() {
        for tag in [
            "en",
            "ja-JP",
            "zh-Hant-TW",
            "es-419",
            "sl-rozaj-biske",
            "de-CH-1901",
            "zh-yue-HK",
            "en-a-bbb-x-a-ccc",
            "x-klingon",
            "i-klingon",
            "EN-gb",
        ] {
            assert!(is_well_formed_tag(tag), "{tag}");
        }
        for tag in [
            "",
            "d",
            "de-",
            "de-D",
            "x",
            "x-",
            "en-a",
            "en-a-x",
            "q-1",
            "de_DE",
            "419",
            "toolongtag",
            "en-GB-GB",
            "en-x-toolongxx",
        ] {
            assert!(!is_well_formed_tag(tag), "{tag}");
        }
    }

    #[test]
    fn t3_prefers_the_language_then_its_primary_subtag_then_english_then_the_first() {
        let values = [
            LangString::new("first"),
            LangString::new("English").with_lang("en"),
            LangString::new("日本語").with_lang("ja-JP"),
        ];
        let document = Document::default();
        assert_eq!(in_language(&document, &values, "en"), Some("English"));
        assert_eq!(in_language(&document, &values, "EN"), Some("English"));
        assert_eq!(in_language(&document, &values, "ja"), Some("日本語"));
        // LG5: a language the text is not held in reads the English one,
        // not the first.
        assert_eq!(in_language(&document, &values, "sv"), Some("English"));
        let british = [
            LangString::new("Deutsch").with_lang("de"),
            LangString::new("Colour").with_lang("en-GB"),
        ];
        assert_eq!(in_language(&document, &british, "ja"), Some("Colour"));
        // With no English, the first.
        let foreign = [
            LangString::new("Deutsch").with_lang("de"),
            LangString::new("日本語").with_lang("ja"),
        ];
        assert_eq!(in_language(&document, &foreign, "sv"), Some("Deutsch"));
        assert_eq!(in_language(&document, &[], "en"), None);
    }

    /// #1307: a text with no language is read as English where no value is
    /// tagged English, and tagged `en` only when it is written.
    #[test]
    fn issue_1307_an_untagged_text_is_read_as_english() {
        let document = Document::default();
        let values = [
            LangString::new("日本語").with_lang("ja"),
            LangString::new("Untagged"),
        ];
        assert_eq!(read_as_english(&document, &values), Some(1));
        // Read as English in a language the text is not held in (LG5), not the first.
        assert_eq!(in_language(&document, &values, "sv"), Some("Untagged"));
        assert_eq!(in_language(&document, &values, "ja"), Some("日本語"));
        // `lang=""` names no language either.
        let empty = [LangString::new("Untagged").with_lang("")];
        assert_eq!(read_as_english(&document, &empty), Some(0));
        let Written::Values(written) = written(&document, &empty, "Edited", "en") else {
            panic!("not written");
        };
        assert_eq!(written, [LangString::new("Edited").with_lang("en")]);
        // Beside a value tagged English, even an empty one, it is not English.
        let tagged = [
            LangString::new("Untagged"),
            LangString::new("").with_lang("en-GB"),
        ];
        assert_eq!(read_as_english(&document, &tagged), None);
        assert_eq!(written_index(&document, &tagged, "en"), Some(1));
        // An untagged value is written in English, never in another language.
        assert_eq!(written_index(&document, &values, "en"), Some(1));
        assert_eq!(written_index(&document, &values, "de"), None);
        // Of two, the first; nothing that reads as nothing.
        let two = [
            LangString::new(""),
            LangString::new("A"),
            LangString::new("B"),
        ];
        assert_eq!(read_as_english(&document, &two), Some(1));
    }

    /// LG1: a text goes into the value in its language, else a new one.
    #[test]
    fn lg1_a_text_is_written_into_its_language_or_added() {
        let document = Document::default();
        let english = [LangString::new("Safe").with_lang("en")];
        let Written::Values(values) = written(&document, &english, "安全", "ja") else {
            panic!("not written");
        };
        assert_eq!(
            values,
            [
                LangString::new("Safe").with_lang("en"),
                LangString::new("安全").with_lang("ja"),
            ]
        );
        // Into the value of the same primary language, which keeps its tag.
        let Written::Values(values) = written(&document, &values, "安全です", "ja-JP") else {
            panic!("not written");
        };
        assert_eq!(values[1], LangString::new("安全です").with_lang("ja"));
        // An empty text where the language has none changes nothing.
        assert_eq!(written(&document, &english, "", "ja"), Written::Unchanged);
        // Emptied, the value goes, leaving no empty value (#1307).
        let Written::Values(values) = written(&document, &english, "", "en") else {
            panic!("not written");
        };
        assert!(values.is_empty());
        // No values: one, tagged.
        let Written::Values(values) = written(&document, &[], "Safe", "ja") else {
            panic!("not written");
        };
        assert_eq!(values, [LangString::new("Safe").with_lang("ja")]);
    }

    /// LG6: a name takes the language chosen; the same text re-tags it.
    #[test]
    fn lg6_a_name_takes_the_language_chosen() {
        let name = LangString::new("Safe").with_lang("en");
        assert_eq!(
            renamed(&name, "安全", Some("ja")),
            Some(LangString::new("安全").with_lang("ja"))
        );
        assert_eq!(
            renamed(&name, "Safe", Some("ja")),
            Some(LangString::new("Safe").with_lang("ja"))
        );
        assert_eq!(renamed(&name, "Safe", Some("en")), None);
        assert_eq!(renamed(&name, "Safe", Some("EN-gb")), None);
        let british = LangString::new("Colour").with_lang("en-GB");
        assert_eq!(
            renamed(&british, "Colours", Some("en")),
            Some(LangString::new("Colours").with_lang("en-GB"))
        );
        // Written in none, it keeps none; with no choice, its own.
        let untagged = LangString::new("Tested");
        assert_eq!(renamed(&untagged, "Tested", Some("")), None);
        assert_eq!(
            renamed(&untagged, "Again", Some("")),
            Some(LangString::new("Again"))
        );
        assert_eq!(
            renamed(&name, "Sure", None),
            Some(LangString::new("Sure").with_lang("en"))
        );
        // An empty text over a name with no content changes nothing.
        let nameless = LangString::new("");
        assert_eq!(renamed(&nameless, "", Some("en")), None);
        assert_eq!(renamed(&nameless, "", Some("ja")), None);
        assert_eq!(renamed(&nameless, "", None), None);
        assert!(is_own_language(Some("de"), "DE"));
        assert!(is_own_language(None, ""));
        assert!(!is_own_language(None, "en"));
    }

    fn named(names: &[(&str, &str)]) -> Document {
        let body: String = names
            .iter()
            .enumerate()
            .map(|(index, (lang, text))| {
                format!(
                    r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g{index}"><name lang="{lang}" content="{text}"/></argumentElement>"#
                )
            })
            .collect();
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><argumentPackage xmi:id="p">{body}</argumentPackage></sacm:AssuranceCasePackage>"#
        );
        sacm::xmi::read(text.as_bytes(), &sacm::xmi::ReadOptions::default())
            .map(|read| read.document().clone())
            .unwrap_or_else(|error| panic!("setup: {error:?}"))
    }

    /// LG4 and the design's Q2: English, and the second language read from
    /// the file.
    #[test]
    fn lg4_the_two_languages_are_read_from_the_file() {
        let two = |names: &[(&str, &str)], interface: &str| {
            let two = EditLanguages::of(&named(names), interface);
            (two.english, two.second, two.others)
        };
        let s = |tag: &str| Some(tag.to_owned());
        // English alone: none in English, the interface's in Japanese.
        assert_eq!(two(&[("en", "A")], "en"), ("en".into(), None, vec![]));
        assert_eq!(two(&[("en", "A")], "ja"), ("en".into(), s("ja"), vec![]));
        // One other language: it, whatever the interface (EN+DE in JA).
        assert_eq!(
            two(&[("en", "A"), ("de", "B")], "ja"),
            ("en".into(), s("de"), vec![])
        );
        // Several: the interface's when held, else the most held, the first
        // used on a tie.
        let several = [("en", "A"), ("de", "B"), ("ja", "C"), ("ja", "D")];
        assert_eq!(
            two(&several, "de-AT"),
            ("en".into(), s("de"), vec!["ja".into()])
        );
        assert_eq!(
            two(&several, "en"),
            ("en".into(), s("ja"), vec!["de".into()])
        );
        let tie = [("fr", "A"), ("de", "B")];
        assert_eq!(two(&tie, "en"), ("en".into(), s("fr"), vec!["de".into()]));
        // A language is its primary subtag: `ja` and `ja-JP` are one,
        // counted together, by the tag used first.
        let regions = [
            ("en", "A"),
            ("de", "B"),
            ("ja", "C"),
            ("de", "D"),
            ("ja-JP", "E"),
            ("ja-JP", "F"),
        ];
        assert_eq!(
            two(&regions, "en"),
            ("en".into(), s("ja"), vec!["de".into()])
        );
        assert_eq!(
            two(&[("en", "A"), ("ja", "B"), ("ja-JP", "C")], "de"),
            ("en".into(), s("ja"), vec![])
        );
        // English as the file holds it.
        assert_eq!(two(&[("en-GB", "A")], "en"), ("en-GB".into(), None, vec![]));
        let languages = EditLanguages::of(&named(&[("en", "A"), ("ja", "B")]), "en");
        assert_eq!(languages.written_in("ja-JP"), Some("ja"));
        assert_eq!(languages.written_in("EN"), Some("en"));
        assert_eq!(languages.written_in("de"), None);
        assert_eq!(languages.written_in(""), None);
        assert_eq!(languages.name_written_in(Some("de"), "de"), s("de"));
        assert_eq!(languages.name_written_in(None, ""), s(""));
        assert_eq!(languages.name_written_in(Some("en"), ""), None);
    }

    /// #1222, W81: what of a pattern's text a use builds in a case: its
    /// values in the case's two languages, and those in no known language.
    /// A text that would be left with nothing to read is built as it is.
    #[test]
    fn issue_1222_a_use_builds_a_text_in_the_cases_two_languages() {
        let value = |lang: &str, text: &str| match lang {
            "" => LangString::new(text),
            lang => LangString::new(text).with_lang(lang),
        };
        let document = Document::new();
        let two = |second: Option<&str>| EditLanguages {
            english: "en".to_owned(),
            second: second.map(str::to_owned),
            others: Vec::new(),
        };
        // The tags of what is built; `None` for the text as it is.
        let built = |second: Option<&str>, values: &[(&str, &str)]| {
            let values: Vec<LangString> = values.iter().map(|(l, t)| value(l, t)).collect();
            two(second).built(&document, &values).map(|built| {
                built
                    .iter()
                    .map(|value| value.lang().unwrap_or_default().to_owned())
                    .collect::<Vec<_>>()
            })
        };
        let both = [("ja", "A"), ("en-GB", "B")];
        assert_eq!(built(None, &both), Some(vec!["en-GB".to_owned()]));
        assert_eq!(built(Some("de"), &both), Some(vec!["en-GB".to_owned()]));
        assert_eq!(built(Some("ja-JP"), &both), None);
        // Neither of the two: as it is.
        assert_eq!(built(None, &[("ja", "A"), ("fr", "B")]), None);
        assert_eq!(built(None, &[("ja", "A"), ("en", "")]), None);
        assert_eq!(built(None, &[]), None);
        // A value in no known language is kept, and is a text to read.
        assert_eq!(
            built(None, &[("ja", "A"), ("", "B"), ("en", "C")]),
            Some(vec![String::new(), "en".to_owned()])
        );
        assert_eq!(
            built(None, &[("ja", "A"), ("", "B")]),
            Some(vec![String::new()])
        );
        assert_eq!(built(None, &[("not a tag", "A"), ("en", "B")]), None);
    }

    /// #1222: the two languages are the case's own. A pattern's copy in it
    /// (TP14) holds Japanese, and more texts than the case: it neither makes
    /// a second language nor outweighs the case's; its texts are read still.
    /// In a pattern file the whole file is the pattern, so each text counts.
    #[test]
    fn issue_1222_a_patterns_copy_is_not_written_in() {
        let claim = |id: &str, lang: &str| {
            format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/><description xmi:id="d_{id}"><content><value lang="{lang}" content="{id}"/></content></description></argumentElement>"#
            )
        };
        let document = |root: &str, own: &str| {
            let text = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"{root}><name content="Case"/><argumentPackage xmi:id="p"><name content="P"/>{own}</argumentPackage><assuranceCasePackage xmi:id="copy" isAbstract="true"><name lang="ja" content="型"/><argumentPackage xmi:id="q"><name content="Q"/>{}{}</argumentPackage></assuranceCasePackage></sacm:AssuranceCasePackage>"#,
                claim("C1", "ja"),
                claim("C2", "ja")
            );
            sacm::xmi::read(text.as_bytes(), &sacm::xmi::ReadOptions::default())
                .map(|read| read.document().clone())
                .unwrap_or_else(|error| panic!("setup: {error:?}"))
        };
        let english = document("", &claim("G1", "en"));
        assert_eq!(languages(&english), ["en", "ja"]);
        assert_eq!(own_languages(&english), ["en"]);
        let two = EditLanguages::of(&english, "en");
        assert_eq!((two.second.as_deref(), two.others.len()), (None, 0));
        assert!(!two.is_third(&english, "de"));
        // The interface's, as in any case in English alone (LG4).
        let two = EditLanguages::of(&english, "de");
        assert_eq!(two.second.as_deref(), Some("de"));

        let german = document("", &claim("G1", "de"));
        let two = EditLanguages::of(&german, "ja");
        assert_eq!((two.second.as_deref(), two.others.len()), (Some("de"), 0));
        assert!(two.is_third(&german, "ja"));
        // Two languages of its own, as many texts in each: the first used,
        // whatever the copy holds more of.
        let both = document("", &(claim("G1", "de") + &claim("G2", "ja")));
        let two = EditLanguages::of(&both, "en");
        assert_eq!(two.second.as_deref(), Some("de"));
        assert_eq!(two.others, ["ja"]);

        let pattern = document(r#" isAbstract="true""#, &claim("G1", "en"));
        assert_eq!(own_languages(&pattern), ["en", "ja"]);
        let two = EditLanguages::of(&pattern, "en");
        assert_eq!(two.second.as_deref(), Some("ja"));
    }

    /// #1322: a second language chosen for the session wins over the
    /// interface language, and what the case's own texts hold wins over
    /// both; a choice against what they hold is refused, with the language
    /// and how many texts hold it.
    #[test]
    fn issue_1322_a_chosen_second_language() {
        let none = SecondChoice::Unchosen;
        let german = SecondChoice::Language("de".to_owned());
        let english = named(&[("en", "A")]);
        // Nothing chosen: LG4 as it is.
        let two = EditLanguages::chosen(&english, "ja", &none);
        assert_eq!(two.second.as_deref(), Some("ja"));
        assert_eq!(
            second_from(&english, "ja", &none),
            Some(SecondFrom::Interface)
        );
        assert_eq!(second_from(&english, "en", &none), None);
        // Chosen: whatever the interface.
        for interface in ["en", "ja"] {
            let two = EditLanguages::chosen(&english, interface, &german);
            assert_eq!(two.second.as_deref(), Some("de"));
            assert_eq!(two.written_in("de-AT"), Some("de"));
            assert_eq!(two.written_in(interface).is_some(), interface == "en");
            assert_eq!(
                second_from(&english, interface, &german),
                Some(SecondFrom::Chosen)
            );
            let alone = EditLanguages::chosen(&english, interface, &SecondChoice::EnglishOnly);
            assert_eq!(alone.second, None);
            assert_eq!(alone.written_in("ja"), None);
            assert_eq!(
                second_from(&english, interface, &SecondChoice::EnglishOnly),
                Some(SecondFrom::Chosen)
            );
            // Nothing held: any choice, from any other.
            for chosen in [&none, &german, &SecondChoice::EnglishOnly] {
                assert_eq!(choice_refused(&english, interface, chosen, &german), None);
                let french = SecondChoice::Language("fr".to_owned());
                assert_eq!(choice_refused(&english, interface, chosen, &french), None);
            }
        }
        assert_eq!(
            choice_refused(
                &english,
                "en",
                &none,
                &SecondChoice::Language("en-GB".to_owned())
            ),
            Some((SECOND_IS_ENGLISH, vec!["en-GB".to_owned()]))
        );
        // The file holds German: it is read from the file, and another
        // language, or English alone, is refused with how many texts hold it.
        let held = named(&[("en", "A"), ("de", "B"), ("de-AT", "C")]);
        assert_eq!(held_second(&held, "en"), Some(("de".to_owned(), 2)));
        assert_eq!(held_second(&english, "ja"), None);
        let french = SecondChoice::Language("fr".to_owned());
        assert_eq!(
            EditLanguages::chosen(&held, "en", &french)
                .second
                .as_deref(),
            Some("de")
        );
        assert_eq!(second_from(&held, "en", &french), Some(SecondFrom::File));
        let refused = Some((SECOND_HELD, vec!["de".to_owned(), "2".to_owned()]));
        assert_eq!(choice_refused(&held, "en", &none, &french), refused);
        assert_eq!(
            choice_refused(&held, "ja", &none, &SecondChoice::EnglishOnly),
            refused
        );
        assert_eq!(choice_refused(&held, "en", &none, &german), None);
        assert_eq!(
            choice_refused(
                &held,
                "en",
                &none,
                &SecondChoice::Language("de-CH".to_owned())
            ),
            None
        );
        // Taken back: never refused; the file's stays.
        assert_eq!(choice_refused(&held, "en", &german, &none), None);
        // Of several held, the one shown now is the second: another of them
        // is not made the second by a choice, and the one shown may be.
        let several = named(&[("en", "A"), ("fr", "B"), ("fr", "C"), ("de", "D")]);
        assert_eq!(
            EditLanguages::chosen(&several, "en", &none)
                .second
                .as_deref(),
            Some("fr")
        );
        assert_eq!(
            choice_refused(&several, "en", &none, &german),
            Some((SECOND_HELD, vec!["fr".to_owned(), "2".to_owned()]))
        );
        assert_eq!(choice_refused(&several, "en", &none, &french), None);
        // A German interface shows German: German may be chosen, and once
        // chosen stays the second in any interface.
        assert_eq!(choice_refused(&several, "de", &none, &german), None);
        assert_eq!(
            EditLanguages::chosen(&several, "en", &german)
                .second
                .as_deref(),
            Some("de")
        );
        assert_eq!(
            choice_refused(&several, "en", &german, &french),
            Some((SECOND_HELD, vec!["de".to_owned(), "1".to_owned()]))
        );
    }

    /// #1772: `en-GB` read as English beside an empty `en` is what an
    /// emptied English field empties, and what a re-tag from it moves.
    #[test]
    fn an_emptied_text_is_the_one_shown_not_an_empty_one_beside_it() {
        let document = Document::default();
        let held = values(&[
            (Some("en"), ""),
            (Some("en-GB"), "Safe"),
            (Some("ja"), "安全"),
        ]);
        assert_eq!(in_language(&document, &held, "en"), Some("Safe"));
        assert!(held_in(&document, &held, "en"));
        assert!(held_elsewhere(&document, &held, "en"));
        assert_eq!(held_index(&document, &held, "en"), Some(1));
        let Written::Values(left) = written(&document, &held, "", "en") else {
            panic!("nothing was emptied");
        };
        assert_eq!(pairs(&left), of(&[(Some("en"), ""), (Some("ja"), "安全")]));
    }

    /// #1772: and it is what a text typed in English is written into, and what
    /// a re-tag to English meets: refused, swapped or replaced, never hidden.
    #[test]
    fn a_text_goes_into_the_one_shown_not_an_empty_one_beside_it() {
        let document = Document::default();
        let held = values(&[(Some("en"), ""), (Some("en-GB"), "Safe"), (Some("ja"), "X")]);
        let Written::Values(new) = written(&document, &held, "New", "en") else {
            panic!("nothing was written");
        };
        assert_eq!(
            pairs(&new),
            of(&[(Some("en"), ""), (Some("en-GB"), "New"), (Some("ja"), "X")])
        );
        let moved = |when| match retagged(&document, &held, "ja", "en", when) {
            Retagged::Values(values) | Retagged::Replaced(values, _) => Ok(pairs(&values)),
            other => Err(other),
        };
        assert_eq!(moved(WhenHeld::Refuse), Err(Retagged::TargetHeld));
        assert_eq!(
            moved(WhenHeld::Swap),
            Ok(of(&[
                (Some("en"), ""),
                (Some("ja"), "Safe"),
                (Some("en"), "X")
            ]))
        );
        assert_eq!(
            moved(WhenHeld::Replace),
            Ok(of(&[(Some("en"), ""), (Some("en"), "X")]))
        );
    }

    /// #1772 (W94, L8): a value naming a term the file does not hold reads
    /// as nothing, and is still not the re-tag's to replace.
    #[test]
    fn a_re_tag_never_replaces_a_text_whose_term_is_missing() {
        let mut held = values(&[(Some("en"), "Sicher")]);
        held.push(
            LangString::default()
                .with_expression("gone")
                .with_lang("de"),
        );
        for when in [WhenHeld::Refuse, WhenHeld::Swap, WhenHeld::Replace] {
            assert_eq!(
                retagged(&Document::default(), &held, "en", "de", when),
                Retagged::Expression
            );
        }
    }
}
