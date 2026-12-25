//! The languages of the case and of the interface, and which one a text is
//! written in.

use crate::contract::{self, EditResult};
use crate::refusals::{NOTHING_OPEN, OUT_OF_DATE, not_made, refused};
use crate::{Core, Kept, gsn_metamodel};
use af_gsn::{commands, view};

impl Core {
    /// The interface language, or on a file the one af-mcp opened the case
    /// in (#806): what an agent reads the case in, and what a write that
    /// names no language is made in.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The language the open case's texts are read in, on the diagram and in
    /// every view the page is given (#1690); with nothing open, the
    /// interface language.
    pub fn reads(&self) -> &str {
        self.open
            .as_ref()
            .map_or(&self.language, |open| &open.reads)
    }

    /// Reads the open case in `language`, one of its two
    /// ([`Core::edit_languages`]), as the panels' switch and its key choose
    /// (#1690): the view and the diagram are derived again at the same
    /// revision, since nothing of the case changes, and nothing is undone. A
    /// text not held in it falls back as LG5 says. Kept until the case is
    /// closed, whatever the interface language becomes. Answers whether what
    /// is shown may have changed: `false` when it was read in it already, or
    /// nothing is open.
    pub fn read_in(&mut self, language: &str) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        open.reads_chosen = true;
        self.reads_now(language.to_owned())
    }

    /// The language a case starts in ([`af_terms::text::EditLanguages::start`]),
    /// while the page has not said one.
    pub(crate) fn start_reading(&mut self) {
        let Some(open) = self.open.as_ref().filter(|open| !open.reads_chosen) else {
            return;
        };
        let document = open.session.document();
        // A new pattern starts as a file does: its names are English.
        let new = open.no_file && !af_gsn::pattern::is_pattern(document);
        let start = af_terms::text::EditLanguages::start(document, &self.language, new);
        self.reads_now(start);
    }

    fn reads_now(&mut self, language: String) -> bool {
        let Some(open) = self.open.as_mut().filter(|open| open.reads != language) else {
            return false;
        };
        open.reads = language;
        // The measurements are kept: they are by text, and only the texts in
        // the other language are new.
        self.layout += 1;
        open.linked.draw(&open.reads);
        open.view = view::view_linked(open.session.document(), &open.reads, &open.linked.linked());
        open.agents_view = None;
        open.diagram = None;
        open.faces_wanted = false;
        // The problem list stays until the document or the review changes:
        // it is the same in every language. What else is made from the view
        // goes.
        let listed = std::mem::take(&mut open.kept.listed);
        open.kept = Kept {
            listed,
            ..Kept::default()
        };
        true
    }

    /// The languages the open case's texts are held in (#806;
    /// `af_terms::text::languages`), those it can be read in: a pattern's
    /// copy's count too. None with nothing open.
    pub fn case_languages(&self) -> Vec<String> {
        self.open
            .as_ref()
            .map(|open| af_terms::text::languages(open.session.document()))
            .unwrap_or_default()
    }

    /// The language the open case is read in when none is asked (MF22): the
    /// first its own texts are held in, never one only a pattern's copy
    /// holds (TP14, #1222). `None` when they name none, or with nothing open.
    pub fn own_language(&self) -> Option<String> {
        let open = self.open.as_ref()?;
        af_terms::text::own_languages(open.session.document())
            .into_iter()
            .next()
    }

    /// The two languages the open case's texts are written in, and the
    /// others it holds (LG2, LG4): read from the case's own texts as they
    /// are now, those inside a pattern's copy left out (TP14, #1222), in the
    /// interface language, with nothing stored. `None` with nothing open.
    pub fn edit_languages(&self) -> Option<contract::EditLanguages> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let two = af_terms::text::EditLanguages::chosen(document, &self.language, &open.second);
        Some(contract::EditLanguages {
            interface: self.language.clone(),
            reads: open.reads.clone(),
            english: two.english,
            second: two.second,
            others: two.others,
            second_from: af_terms::text::second_from(document, &self.language, &open.second)
                .map(contract::SecondFrom::from),
        })
    }

    /// The language LG4 falls back to while the open case's own texts hold
    /// none but English: the second language the person chose for the
    /// session, `en` for English alone, else the interface language
    /// (#1322). What its texts are written in is read with it, in the
    /// interface's checks and in an agent's alike, and proposals are made
    /// with it (LG7); what they are read in is another choice
    /// ([`Core::reads`]).
    pub(crate) fn fallback(&self) -> String {
        match self.open.as_ref() {
            Some(open) => open.second.fallback(&self.language).to_owned(),
            None => self.language.clone(),
        }
    }

    /// Chooses the open case's second language for the session (#1322):
    /// `language`, or with `None` English alone. Nothing is written to the
    /// file, its revision stays and nothing is undone: the file holds the
    /// language once a text is written in it (LG4). Refused, with nothing
    /// chosen, when nothing is open (`AF-EDIT-007`), when `language` is not
    /// a well-formed tag (`AF-EDIT-128`) or is English (`AF-EDIT-133`), and
    /// when the case's own texts hold another language besides English
    /// (`AF-EDIT-132`, with that language and how many texts hold it).
    pub fn choose_second_language(&mut self, language: Option<&str>) -> contract::SecondLanguage {
        let choice = match language {
            None => af_terms::text::SecondChoice::EnglishOnly,
            Some(tag) if !af_terms::text::is_well_formed_tag(tag) => {
                return contract::SecondLanguage::refused(
                    commands::Refusal::LanguageTagMalformed.code(),
                    vec![tag.to_owned()],
                );
            }
            Some(tag) => af_terms::text::SecondChoice::Language(tag.to_owned()),
        };
        self.set_second(choice)
    }

    /// Takes back the choice of the open case's second language
    /// (#1322): LG4 then reads it from the file, else from the interface
    /// language. Never refused while a case is open: once a text is
    /// written in the language chosen, the file holds it, and it stays the
    /// second.
    pub fn clear_second_language(&mut self) -> contract::SecondLanguage {
        self.set_second(af_terms::text::SecondChoice::Unchosen)
    }

    fn set_second(&mut self, choice: af_terms::text::SecondChoice) -> contract::SecondLanguage {
        let Some(open) = self.open.as_mut() else {
            return contract::SecondLanguage::refused(NOTHING_OPEN, Vec::new());
        };
        // Nothing is written in a file open read only (GF-1).
        if open.read_only {
            return contract::SecondLanguage::refused(gsn_metamodel::EDIT_READ_ONLY, Vec::new());
        }
        // What the case holds, not a proposal shown over it (PP3).
        if let Some((code, arguments)) = af_terms::text::choice_refused(
            open.case().document(),
            &self.language,
            &open.second,
            &choice,
        ) {
            return contract::SecondLanguage::refused(code, arguments);
        }
        open.second = choice;
        match self.edit_languages() {
            Some(languages) => contract::SecondLanguage::Chosen { languages },
            None => contract::SecondLanguage::refused(NOTHING_OPEN, Vec::new()),
        }
    }

    /// LG7: the one of the open case's two languages a text asked to be
    /// written in `asked` is written in ([`af_terms::text::EditLanguages`]):
    /// `ja` for `ja-JP` in a case that holds `ja`. Refused with
    /// `AF-EDIT-127` for any other; with nothing open, `asked`, which the
    /// edit then refuses as it refuses any.
    pub(crate) fn written_in(&self, asked: &str) -> Result<String, EditResult> {
        let Some(open) = self.open.as_ref() else {
            return Ok(asked.to_owned());
        };
        af_terms::text::EditLanguages::of(open.session.document(), &self.fallback())
            .written_in(asked)
            .map(str::to_owned)
            .ok_or_else(|| refused(af_terms::text::LANGUAGE_NOT_EDITED))
    }

    /// [`Core::written_in`] for a name now in `held` (LG6), which may also
    /// be written in the language it has (empty for none).
    pub(crate) fn name_written_in(
        &self,
        held: Option<String>,
        asked: &str,
    ) -> Result<String, EditResult> {
        let Some(open) = self.open.as_ref() else {
            return Ok(asked.to_owned());
        };
        af_terms::text::EditLanguages::of(open.session.document(), &self.fallback())
            .name_written_in(held.as_deref(), asked)
            .ok_or_else(|| refused(af_terms::text::LANGUAGE_NOT_EDITED))
    }

    /// The language a name is written in when none is chosen (the page's
    /// write before it offers the two, LG2): the one it has, so that a
    /// change to an English name in the Japanese interface leaves it
    /// English (LG1); for a name with none, none, and for a name not yet
    /// written, English, as [`af_terms::text::first_written`] tags one.
    /// The name of the element `id`, or with `None` of the pattern's first
    /// root (W77).
    pub(crate) fn kept_name_language(&self, id: Option<&str>) -> String {
        let name = self.open.as_ref().and_then(|open| {
            let document = open.session.document();
            match id {
                Some(id) => document.get(id),
                None => document.roots().next(),
            }?
            .name()
            .cloned()
        });
        match name {
            Some(name) => match name.lang() {
                Some(lang) => lang.to_owned(),
                None if !name.content().unwrap_or_default().is_empty() => String::new(),
                None => af_terms::text::DEFAULT_LANGUAGE.to_owned(),
            },
            None => af_terms::text::DEFAULT_LANGUAGE.to_owned(),
        }
    }

    /// The `lang` of the name of the element `id` in the open document:
    /// `None` when it has none, or there is no such element.
    pub(crate) fn name_language(&self, id: &str) -> Option<String> {
        let open = self.open.as_ref()?;
        let element = open.session.document().get(id)?;
        element.name()?.lang().map(str::to_owned)
    }

    /// Changes the interface language. The open case is read in the language
    /// it was (#1690), unless the page has not said one yet: it then starts
    /// in this one, as a case opened in it does. Its second language may be
    /// another now (LG4), so the page reads again what it shows: a new
    /// layout of the same revision.
    pub fn set_language(&mut self, language: &str) {
        if language == self.language {
            return;
        }
        self.language = language.to_owned();
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.agents_view = None;
        }
        self.start_reading();
    }

    /// The texts of the open case that have no language, and, with
    /// `language`, how many tagging them with it would tag and leave (#1195,
    /// W92): what the person sees before choosing. `None` when nothing is
    /// open.
    pub fn untagged_texts(&self, language: Option<&str>) -> Option<contract::UntaggedTexts> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let counts = commands::untagged(document, language);
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let refusal = if open.read_only {
            Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
        } else {
            language.and_then(|language| {
                if !af_terms::text::is_well_formed_tag(language) {
                    Some(commands::Refusal::LanguageTagMalformed.code().to_owned())
                } else if af_terms::text::EditLanguages::of(document, &self.fallback())
                    .is_third(document, language)
                {
                    Some(commands::Refusal::LanguageThird.code().to_owned())
                } else {
                    None
                }
            })
        };
        Some(contract::UntaggedTexts {
            revision: self.revision,
            texts: count(counts.texts),
            tagged: count(counts.tagged),
            left: count(counts.left),
            held: af_terms::text::own_languages(document),
            refusal,
        })
    }

    /// Tags each text of the open case that has no language with
    /// `language`, a BCP 47 tag the person chose (#1195, W92), as asked at
    /// `revision`: asked at another, it is refused (AF-EDIT-009). One undo
    /// step; `Unchanged` when no text was tagged. A tag that is not
    /// well-formed is refused (AF-EDIT-128), and one that is neither English
    /// nor the case's second language once it holds one (AF-EDIT-129).
    pub fn tag_untagged(&mut self, language: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let fallback = open.second.fallback(&self.language);
        let two = af_terms::text::EditLanguages::of(open.session.document(), fallback);
        if af_terms::text::is_well_formed_tag(language)
            && two.is_third(open.session.document(), language)
        {
            return refused(commands::Refusal::LanguageThird.code());
        }
        match open.session.tag_untagged(language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }
}
