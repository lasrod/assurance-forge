//! A pattern: described, declared, previewed, used and instantiated.

use crate::contract::{self, EditResult};
use crate::exporting::mark_terms;
use crate::refusals::{
    ARCHITECTURE_READ_ONLY, NOT_MADE, NOTHING_OPEN, OUT_OF_DATE, not_made, refused,
};
use crate::registers::problem_list;
use crate::{Core, agent, convert, recovery};
use af_gsn::{commands, view};
use sacm::xmi::{self, Mode, ReadOptions};

impl Core {
    /// The patterns of the library the page shows, for agents to read
    /// (`patterns` and `pattern`; TP15, #900), in place of what it told
    /// before. Each is keyed `source/name@digest`, the start of the SHA-256
    /// of its text, so a key names one text. A source that is not `shipped`,
    /// `picked` or `folder` and its number, and a name that is empty or
    /// holds a folder, leave the pattern out: the page names no place on
    /// disk; so does a text that is no pattern file, read here once.
    pub fn set_pattern_library(&mut self, patterns: Vec<contract::LibraryPattern>) {
        self.library = agent::keyed(patterns, std::mem::take(&mut self.library));
    }

    /// The topic written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_pattern_text(&mut self, topic: contract::PatternTopic, text: &str) -> EditResult {
        let language = self.language.clone();
        self.set_pattern_text_as(topic, text, &language, false)
    }

    /// [`Core::set_pattern_text_as`], `language` checked to be one of the
    /// case's two.
    pub fn set_pattern_text_in(
        &mut self,
        topic: contract::PatternTopic,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_pattern_text_as(topic, text, language, true)
    }

    /// Sets the topic `topic` of the open pattern's description to `text`
    /// (W77) in `language`, one of the two ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`): a topic held in several languages into its value in
    /// it, or a new one, as a statement is set (W17, LG1); the name taking
    /// it (LG6); the identifier and the version in none. Refused with
    /// `AF-EDIT-090` in a case. Like `set_text`, it takes no revision: the
    /// description of the file open is set.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_pattern_text_as(
        &mut self,
        topic: contract::PatternTopic,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match topic {
            contract::PatternTopic::Name if !checked => Ok(self.kept_name_language(None)),
            _ if !checked => Ok(language.to_owned()),
            contract::PatternTopic::Identifier | contract::PatternTopic::Version => {
                Ok(language.to_owned())
            }
            // The name is the first root's (W77).
            contract::PatternTopic::Name => {
                let held = self.open.as_ref().and_then(|open| {
                    let root = open.session.document().roots().next()?;
                    root.name()?.lang().map(str::to_owned)
                });
                self.name_written_in(held, language)
            }
            _ => self.written_in(language),
        };
        let language = match language {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .set_pattern_text(convert::pattern_topic(topic), text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Declares `token`, a token in curly brackets the open pattern's texts
    /// use, a parameter of the pattern (W79; TP5): an abstract term written
    /// so, with `definition` when not empty, in the file's first glossary,
    /// or in one made for it named `new_package_name`, the interface's word
    /// for a glossary. `Applied` with the term as its element. Refused with
    /// `AF-EDIT-091` in a case, `AF-EDIT-092` for what is not one token,
    /// `AF-EDIT-093` for a token a term is written as already. Like
    /// `set_text`, it takes no revision: a token is declared by what it
    /// says, whatever changed since.
    pub fn declare_parameter(
        &mut self,
        token: &str,
        definition: &str,
        new_package_name: &str,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.declare_parameter(
            token,
            definition,
            new_package_name,
            Some(&self.language),
        ) {
            Ok((declared, record)) => self.changed(&record, Some(declared.term)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// What Use pattern… asks of the pattern file whose text is `text`
    /// (W80, W81; TP11), its texts in the interface language: `Form`, or
    /// `Refused` with `AF-EDIT-094` for a text that is not a pattern file
    /// read strictly, and `AF-EDIT-095` to `AF-EDIT-100` or `AF-EDIT-145`
    /// for a pattern no use can be made of. Nothing need be open.
    pub fn pattern_form(&self, text: &str) -> contract::PatternFormResult {
        let refused = |code: &str| contract::PatternFormResult::Refused {
            code: code.to_owned(),
            line: None,
        };
        if af_gsn::lines::ids(text.as_bytes()) > af_gsn::lines::IDS_MAX {
            return refused(commands::Refusal::PatternLines.code());
        }
        let Ok(read) = xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) else {
            return refused(commands::Refusal::NotAPattern.code());
        };
        match commands::pattern_form(read.document(), self.reads()) {
            Ok(form) => contract::PatternFormResult::Form {
                form: Box::new(convert::pattern_form(form)),
            },
            Err(refusal) => contract::PatternFormResult::Refused {
                code: refusal.code().to_owned(),
                line: convert::unbuilt_line(read.document(), self.reads()),
            },
        }
    }

    /// What Instantiate… on the node `id` of the open case asks (pattern
    /// templates plan, T10; TP17): the Goal the branch hangs from, and the
    /// form of the pattern the branch would make once moved into a pattern
    /// package, its texts in the interface language. Its elements keep the
    /// case's ids, so the answers name them as `use_pattern` and
    /// `pattern_preview` with `instantiate` read them. Nothing changes.
    pub fn instantiate_form(&self, id: &str) -> contract::InstantiateFormResult {
        let refused = |code: &str| contract::InstantiateFormResult::Refused {
            code: code.to_owned(),
            line: None,
        };
        let Some(open) = self.open.as_ref() else {
            return refused(NOTHING_OPEN);
        };
        if open.architecture {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let (goal, pattern) =
            match commands::branch_pattern(open.session.document(), &open.view, id) {
                Ok(made) => made,
                Err(commands::AddError::Refused(refusal)) => return refused(refusal.code()),
                Err(commands::AddError::Edit(_)) => return refused(NOT_MADE),
            };
        match commands::pattern_form(&pattern, &open.reads) {
            Ok(form) => contract::InstantiateFormResult::Form {
                goal,
                form: Box::new(convert::pattern_form(form)),
            },
            Err(refusal) => contract::InstantiateFormResult::Refused {
                code: refusal.code().to_owned(),
                line: convert::unbuilt_line(&pattern, &open.reads),
            },
        }
    }

    /// What the Patterns panel shows of the pattern file whose text is
    /// `text` (TP9): its name, identifier, version and intent in the
    /// interface language, its problem list as it would be opened, why Use
    /// pattern… would refuse it, and a digest of its content as a copy
    /// compares it (TP14). `Refused` with `AF-EDIT-094` for a text that is
    /// not a pattern file read strictly, and `AF-EDIT-146` for one of more
    /// lines than a file is opened with. Nothing need be open, and nothing
    /// open changes.
    pub fn pattern_summary(&self, text: &str) -> contract::PatternSummaryResult {
        use af_gsn::pattern::PatternTopic;
        let not_a_pattern = || contract::PatternSummaryResult::Refused {
            code: commands::Refusal::NotAPattern.code().to_owned(),
        };
        let too_many = || contract::PatternSummaryResult::Refused {
            code: commands::Refusal::PatternLines.code().to_owned(),
        };
        if af_gsn::lines::ids(text.as_bytes()) > af_gsn::lines::IDS_MAX {
            return too_many();
        }
        let Ok(output) = xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        ) else {
            return not_a_pattern();
        };
        let read = output.diagnostics().to_vec();
        let document = output.into_document();
        if af_gsn::lines::too_many(&document) {
            return too_many();
        }
        let Some(file) = af_gsn::pattern::pattern(&document, &self.language) else {
            return not_a_pattern();
        };
        let view = view::view(&document, &self.language);
        let listed = af_problems::problems(&read, &document, &view);
        let list = problem_list(listed, &document, &view, 0, &af_review::Review::new());
        let intent = file.text(PatternTopic::Intent).map(str::to_owned);
        let applicability = file.text(PatternTopic::Applicability).map(str::to_owned);
        let consequences = file.text(PatternTopic::Consequences).map(str::to_owned);
        let language_of = |topic| af_gsn::pattern::topic_language(&document, topic, &self.language);
        contract::PatternSummaryResult::Summary {
            summary: Box::new(contract::PatternSummary {
                name: file.name,
                identifier: file.identifier,
                version: file.version,
                intent,
                applicability,
                consequences,
                name_language: language_of(PatternTopic::Name),
                intent_language: language_of(PatternTopic::Intent),
                applicability_language: language_of(PatternTopic::Applicability),
                consequences_language: language_of(PatternTopic::Consequences),
                problems: list.problems,
                counts: list.counts,
                unusable: commands::pattern_form(&document, &self.language)
                    .err()
                    .map(|refusal| refusal.code().to_owned()),
                content: recovery::digest(commands::content_key(&document).as_bytes()),
            }),
        }
    }

    /// What the use of the pattern whose file text is `text` that `ask`
    /// says would leave (W80: the dialog's preview), made on a copy of the
    /// document: the Goal's branch, laid out, with the nodes it adds marked.
    /// Nothing of the case, its revision or its diagram changes. Refused as
    /// [`Core::use_pattern`] refuses, the revision aside, and with
    /// `AF-EDIT-007` when nothing is open or the fonts are not handed in.
    pub fn pattern_preview(
        &mut self,
        text: &str,
        ask: &contract::PatternUseAsk,
    ) -> contract::PatternPreview {
        let refused = |code: &str| contract::PatternPreview::Refused {
            code: code.to_owned(),
        };
        let fallback = self.fallback();
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return refused(NOTHING_OPEN);
        };
        if open.architecture && ask.goal.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let values: Vec<af_session::PatternValue> =
            ask.values.iter().map(convert::pattern_value).collect();
        let balls: Vec<af_session::PatternBall> =
            ask.balls.iter().map(convert::pattern_ball).collect();
        let choices: Vec<af_session::PatternChoice> =
            ask.choices.iter().map(convert::pattern_choice).collect();
        let previewed = if ask.instantiate {
            open.session.preview_instantiate(
                &open.view,
                ask.goal.as_deref().unwrap_or_default(),
                &values,
                &balls,
                &choices,
                &self.language,
            )
        } else {
            open.session.preview_pattern(
                &open.view,
                text,
                None,
                ask.goal.as_deref(),
                open.package.as_deref(),
                &values,
                &balls,
                &choices,
                ask.take_statement,
                &self.language,
                // The case's two, with the second chosen (#1322).
                &fallback,
            )
        };
        let (document, used) = match previewed {
            Ok(previewed) => previewed,
            Err(commands::AddError::Refused(refusal)) => return refused(refusal.code()),
            Err(commands::AddError::Edit(_)) => return refused(NOT_MADE),
        };
        let after = view::view(&document, &open.reads);
        let branch = view::branch(&after, &used.top);
        let before: std::collections::HashSet<&str> = open
            .view
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        let added = branch
            .nodes
            .iter()
            .filter(|node| !before.contains(node.id.as_str()))
            .map(|node| node.id.clone())
            .collect();
        let lines_before: std::collections::HashSet<&str> = open
            .view
            .edges
            .iter()
            .map(|edge| edge.relationship.as_str())
            .collect();
        let mut added_lines: Vec<String> = branch
            .edges
            .iter()
            .filter(|edge| !lines_before.contains(edge.relationship.as_str()))
            .map(|edge| edge.relationship.clone())
            .collect();
        added_lines.dedup();
        let changed = ask
            .goal
            .iter()
            .filter(|_| ask.take_statement && !ask.instantiate)
            .cloned()
            .collect();
        let mut laid = engine.layout(&branch);
        if engine.wants_faces() {
            return refused(contract::FACES_WANTED);
        }
        mark_terms(engine, &document, &branch, &open.reads, &mut laid);
        // A term's width wants them as a text does (#1124).
        if engine.wants_faces() {
            return refused(contract::FACES_WANTED);
        }
        contract::PatternPreview::Preview {
            diagram: Box::new(convert::diagram(&laid)),
            added,
            added_lines,
            changed,
        }
    }

    /// Uses the pattern whose file text is `text` as `ask` says (W80, W81;
    /// TP10 to TP14), as asked at `revision`: on a Goal, or on a new
    /// top-level Goal in the package shown. One command and one undo step;
    /// `Applied` with the Goal that stands for the pattern's top as its
    /// element. Refused with `AF-EDIT-009` for another revision,
    /// `AF-EDIT-088` with no Goal while the architecture view is shown, and
    /// as [`af_session::Session::use_pattern`] refuses.
    pub fn use_pattern(
        &mut self,
        text: &str,
        ask: &contract::PatternUseAsk,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let fallback = self.fallback();
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        if open.architecture && ask.goal.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let values: Vec<af_session::PatternValue> =
            ask.values.iter().map(convert::pattern_value).collect();
        let balls: Vec<af_session::PatternBall> =
            ask.balls.iter().map(convert::pattern_ball).collect();
        let choices: Vec<af_session::PatternChoice> =
            ask.choices.iter().map(convert::pattern_choice).collect();
        let home = open.package.clone();
        let made = if ask.instantiate {
            open.session.instantiate(
                &open.view,
                ask.goal.as_deref().unwrap_or_default(),
                &values,
                &balls,
                &choices,
                &self.language,
            )
        } else {
            open.session.use_pattern(
                &open.view,
                text,
                None,
                ask.goal.as_deref(),
                home.as_deref(),
                &values,
                &balls,
                &choices,
                ask.take_statement,
                &self.language,
                // The case's two, with the second chosen (#1322).
                &fallback,
            )
        };
        match made {
            Ok((used, record)) => self.changed(&record, Some(used.top)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the pattern package `id`, the copy of a pattern a use made,
    /// whole (W82; pattern templates plan, TP14, T5), as the Case Explorer
    /// of `revision` offered it: one asked for at another revision is
    /// refused (AF-EDIT-009); one an instance names, with AF-EDIT-106.
    /// Shown, the whole case is shown after it.
    pub fn remove_pattern(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_pattern(id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }
}
