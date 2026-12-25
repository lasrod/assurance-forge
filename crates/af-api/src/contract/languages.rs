//! The languages of a case's texts.

use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The languages the open case's texts are written in (LG2, LG4 of
/// `docs/roadmap/languages.md`; `Core::edit_languages`), read from the file
/// at the revision shown, with nothing stored: from the case's own texts,
/// not those inside a pattern's copy in it. A description, a pattern's
/// topic, a participant text, a ball's label, a definition and a location
/// are written in one of the two, chosen, into the value in it or a new one
/// beside the others (LG1); a name is replaced and takes the one chosen
/// (LG6). Any other is refused with `AF-EDIT-127`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EditLanguages {
    /// The interface language, which chooses the second language (LG4).
    pub interface: String,
    /// The language the case's texts are read in now, on the diagram and in
    /// every view (#1690; `Core::read_in`): one of the two, which a text not
    /// held in it falls back from (LG5). Optional in TypeScript, as
    /// `second_from` is.
    #[cfg_attr(feature = "typescript", ts(optional, as = "Option<String>"))]
    pub reads: String,
    /// English: the first English tag the texts are held in (`en-GB` in a
    /// case written so), else `en` (LG3).
    pub english: String,
    /// The second language: the one language other than English the texts
    /// are held in, a language being its primary subtag (`ja` and `ja-JP`
    /// one, by the tag used first); of several, the one chosen for the
    /// session or else the interface language when the texts hold it, else
    /// the one most texts are held in, the first used on a tie; when they
    /// hold none, the one chosen for the session (#1322), else the
    /// interface language when it is not English. Null for a case held in
    /// English alone shown in English, or chosen to be English alone: then
    /// only English is written.
    pub second: Option<String>,
    /// The other languages the texts are held in, in the order the file
    /// first uses them: kept, and shown read-only, never written (LG2).
    pub others: Vec<String>,
    /// Where `second` comes from (#1322): the case's own texts, the
    /// person's choice for the session (English alone when `second` is
    /// null), or the interface language. Null when there is no second
    /// language and none was chosen. Optional in TypeScript, as an older
    /// core and the interface's stand-ins say nothing of it.
    #[cfg_attr(feature = "typescript", ts(optional = nullable))]
    pub second_from: Option<SecondFrom>,
}

/// Where a case's second language comes from (#1322; `EditLanguages`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum SecondFrom {
    /// The case's own texts hold it (LG4): it stays whatever is chosen.
    File,
    /// The person chose it, or English alone, for the session: nothing is
    /// stored until a text is written in it.
    Chosen,
    /// The interface language, with nothing chosen and the texts holding
    /// none but English (LG4).
    Interface,
}

impl From<af_terms::text::SecondFrom> for SecondFrom {
    fn from(from: af_terms::text::SecondFrom) -> Self {
        match from {
            af_terms::text::SecondFrom::File => Self::File,
            af_terms::text::SecondFrom::Chosen => Self::Chosen,
            af_terms::text::SecondFrom::Interface => Self::Interface,
        }
    }
}

/// What choosing, or taking back, the open case's second language gave
/// (#1322; `Core::choose_second_language`, `Core::clear_second_language`).
/// The file, its revision and its history are unchanged either way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum SecondLanguage {
    /// Made: the case's languages now.
    Chosen { languages: EditLanguages },
    /// Nothing changed: nothing is open (`AF-EDIT-007`), the language is
    /// no well-formed tag (`AF-EDIT-128`, with the tag) or is English
    /// (`AF-EDIT-133`, with the tag), or the case's own texts hold another
    /// second language (`AF-EDIT-132`, with that language and how many of
    /// its texts hold it).
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

impl SecondLanguage {
    pub(crate) fn refused(code: &str, arguments: Vec<String>) -> Self {
        Self::Refused {
            code: code.to_owned(),
            arguments,
        }
    }
}

/// The texts of the open case that have no language (#1195, W92;
/// `Core::untagged_texts`): what tagging them with a language the person
/// chooses would do, said before it is made. A text is a name, a
/// description's value (a statement), an evidence location's, a ball's
/// label's, a pattern topic's or a participant text's, that reads as
/// something and has no `lang`; never one inside a pattern's copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct UntaggedTexts {
    /// The revision it was counted at.
    pub revision: u32,
    /// How many texts have no language.
    pub texts: u32,
    /// With a language asked, how many of them tagging with it tags; 0
    /// when none is asked.
    pub tagged: u32,
    /// With a language asked, how many it leaves with none: each holds a
    /// value in that language already, or several with none, and a text
    /// may not hold two values in one language (SACM 2.3 §8.5).
    pub left: u32,
    /// The languages the case's own texts are held in, in the order the
    /// file first uses them, those inside a pattern's copy left out: which
    /// of the two languages the case holds, and which the interface
    /// supplies (LG4).
    pub held: Vec<String>,
    /// Why the texts cannot be tagged with the language asked: `AF-EDIT-128`
    /// when it is no language tag, `AF-EDIT-129` when it is neither English
    /// nor the second language of a case that holds one, `AF-EDIT-126` for
    /// a file open read-only.
    /// Null when they can, or when none is asked and the file can be
    /// edited.
    pub refusal: Option<String>,
}

/// A text as it is held in each language (LG2, LG5 of
/// `docs/roadmap/languages.md`): what Element Properties shows a field per
/// language from, English and the second language edited (a value with no
/// language read as English, #1307), the others read-only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Default)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LangText {
    /// Each value that reads as something, in the order the file holds
    /// them; an `ExpressionLangString` read as its term (L8).
    pub values: Vec<LangValue>,
    /// The place in `values` of the one shown in the interface language
    /// (LG5): the value in it, else the English one, else the first. Null
    /// when none reads as something.
    pub shown: Option<u32>,
    /// The place in `values` of the one with no language that is read as
    /// English (#1307): with no value tagged English, the first untagged
    /// that is not a term's text. It is shown and edited as the English
    /// text, and tagged `en` only when it is written. Absent when there is
    /// none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub english: Option<u32>,
}

/// One value of a text (LG2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LangValue {
    /// Its `lang` as the file has it, such as `en`, `ja` or `en-GB`; null
    /// for a value with none, which is in no known language (LG8): read as
    /// English where it is the text's `english`, else shown read-only.
    pub lang: Option<String>,
    pub text: String,
}
