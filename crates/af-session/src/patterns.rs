//! The changes of a pattern, and a pattern used in a case.

use crate::Session;
use crate::command::{Command, PatternBall, PatternChoice, PatternValue};
use crate::record::ChangeRecord;
use af_gsn::commands::{self, AddError, Line, TextSet};
use af_gsn::pattern::PatternTopic;
use af_gsn::view::{MultiplicityKind, View};
use sacm::model::Document;

/// The pattern file whose text is `text`, read strictly as a file is
/// opened; AF-EDIT-094 when it does not read, or is no pattern.
fn read_pattern(text: &str) -> Result<Document, AddError> {
    use sacm::xmi::{self, Mode, ReadOptions};
    let not_a_pattern = AddError::Refused(commands::Refusal::NotAPattern);
    let read = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .map_err(|_| not_a_pattern)?
    .into_document();
    if af_gsn::pattern::is_pattern(&read) {
        Ok(read)
    } else {
        Err(AddError::Refused(commands::Refusal::NotAPattern))
    }
}

/// The pattern a use reads: the file whose text is `pattern`, or with
/// `copy`, the pattern package of that id the case holds already, as a
/// pattern file holds it (T8; TP15). AF-EDIT-109 for both or neither, or a
/// copy that is no pattern package of `document`.
fn pattern_of(
    document: &Document,
    pattern: &str,
    copy: Option<&str>,
) -> Result<Document, AddError> {
    // In a pattern, a use is refused before what it names is read, as
    // `commands::use_pattern` refuses it (AF-EDIT-102).
    if af_gsn::pattern::is_pattern(document) {
        return Err(AddError::Refused(commands::Refusal::PatternInPattern));
    }
    let unknown = AddError::Refused(commands::Refusal::PatternSourceUnknown);
    match copy {
        Some(_) if !pattern.is_empty() => Err(unknown),
        Some(copy) => af_gsn::pattern::copy_as_pattern(document, copy).ok_or(unknown),
        None if pattern.is_empty() => Err(unknown),
        None => read_pattern(pattern),
    }
}

/// Uses the pattern whose file text is `pattern`, or the copy `copy` of one
/// in `document`, as [`commands::use_pattern`] builds it from the session's
/// answers.
#[allow(clippy::too_many_arguments)]
fn apply_pattern(
    document: &mut Document,
    view: &View,
    pattern: &str,
    copy: Option<&str>,
    goal: Option<&str>,
    package: Option<&str>,
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
    take_statement: bool,
    language: &str,
    interface: &str,
) -> Result<commands::Used, AddError> {
    let read = pattern_of(document, pattern, copy)?;
    if af_gsn::lines::too_many(&read) {
        return Err(AddError::Refused(commands::Refusal::PatternLines));
    }
    let (given, answers, chosen) = answers_of(values, balls, choices);
    let before = document.clone();
    let used = commands::use_pattern(
        document,
        view,
        &commands::PatternUse {
            pattern: &read,
            goal,
            package,
            values: &given,
            balls: &answers,
            choices: &chosen,
            take_statement,
            language,
        },
        interface,
    )?;
    within_the_limit(document, before)?;
    Ok(used)
}

/// Puts `document` back as it was `before`, and refuses, when an instance
/// has left it with more lines than a file is opened with: a list in a
/// pattern makes its lines again for each of its instances, and a case saved
/// with more would not open again.
fn within_the_limit(document: &mut Document, before: Document) -> Result<(), AddError> {
    if af_gsn::lines::too_many(document) {
        *document = before;
        return Err(AddError::Refused(commands::Refusal::PatternLines));
    }
    Ok(())
}

/// Instantiates the pattern drawn at the node `element` of `document`, as
/// [`commands::instantiate`] builds it from the session's answers (T10).
fn apply_instantiate(
    document: &mut Document,
    view: &View,
    element: &str,
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
    language: &str,
) -> Result<commands::Used, AddError> {
    let (given, answers, chosen) = answers_of(values, balls, choices);
    let before = document.clone();
    let used = commands::instantiate(
        document,
        view,
        &commands::Instantiation {
            node: element,
            values: &given,
            balls: &answers,
            choices: &chosen,
            language,
        },
    )?;
    within_the_limit(document, before)?;
    Ok(used)
}

/// The session's answers to a use, as [`commands::use_pattern`] reads them.
fn answers_of(
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
) -> (
    Vec<(String, String)>,
    Vec<commands::BallAnswer>,
    Vec<commands::ChoiceAnswer>,
) {
    let pairs = |values: &[PatternValue]| -> Vec<(String, String)> {
        values
            .iter()
            .map(|each| (each.token.clone(), each.value.clone()))
            .collect()
    };
    let given = pairs(values);
    let answers: Vec<commands::BallAnswer> = balls
        .iter()
        .map(|ball| match ball {
            PatternBall::Many {
                element,
                within,
                instances,
            } => commands::BallAnswer::Many {
                element: element.clone(),
                within: within.clone(),
                instances: instances.iter().map(|row| pairs(row)).collect(),
            },
            PatternBall::Optional {
                element,
                within,
                included,
            } => commands::BallAnswer::Optional {
                element: element.clone(),
                within: within.clone(),
                included: *included,
            },
        })
        .collect();
    let chosen: Vec<commands::ChoiceAnswer> = choices
        .iter()
        .map(|choice| commands::ChoiceAnswer {
            element: choice.element.clone(),
            within: choice.within.clone(),
            chosen: choice.chosen.clone(),
        })
        .collect();
    (given, answers, chosen)
}

impl Session {
    /// Sets the topic `topic` of the pattern's description to `text`, a text
    /// in `language` for a topic held in several languages (W77). `None`
    /// when it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_pattern_text`] refuses, AF-EDIT-090 in a case;
    /// the document and the revision are then unchanged.
    pub fn set_pattern_text(
        &mut self,
        topic: PatternTopic,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_pattern_text(&mut self.document, topic, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPatternText {
            topic,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Declares `token` a parameter of the pattern, with `definition`, in
    /// the file's first glossary or one made for it named
    /// `new_package_name`, in `new_package_language` (W79).
    ///
    /// # Errors
    ///
    /// What [`commands::declare_parameter`] refuses, AF-EDIT-091 in a case,
    /// AF-EDIT-092 for what is not one token, AF-EDIT-093 for a token a term
    /// is written as already; the document and the revision are then
    /// unchanged.
    pub fn declare_parameter(
        &mut self,
        token: &str,
        definition: &str,
        new_package_name: &str,
        new_package_language: Option<&str>,
    ) -> Result<(commands::Declared, ChangeRecord), AddError> {
        let before = self.document.clone();
        let declared = commands::declare_parameter(
            &mut self.document,
            token,
            definition,
            new_package_name,
            new_package_language,
        )?;
        let command = Command::DeclareParameter {
            token: token.to_owned(),
            definition: definition.to_owned(),
            new_package_name: new_package_name.to_owned(),
            new_package_language: new_package_language.map(str::to_owned),
        };
        let record = self.made(before, command, &declared.mutation)?;
        Ok((declared, record))
    }

    /// Uses the pattern whose file text is `pattern`, or with `copy` the
    /// pattern package of that id the case holds (T8), on the Goal `goal`,
    /// or on a new top-level Goal in `package` (W80, W81; TP10 to TP14), as
    /// [`commands::use_pattern`] builds it: one undo step. `view` is the
    /// view of the document as it is now; the pattern's texts are read in
    /// `language`, and the nodes built in the case's two languages, read
    /// with the interface language `interface` (LG4, #1222).
    ///
    /// # Errors
    ///
    /// AF-EDIT-094 for a text that is not a pattern file read strictly;
    /// AF-EDIT-109 for both a text and a copy, neither, or a copy that is
    /// no pattern package of the case;
    /// what [`commands::use_pattern`] refuses. The document and the
    /// revision are then unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn use_pattern(
        &mut self,
        view: &View,
        pattern: &str,
        copy: Option<&str>,
        goal: Option<&str>,
        package: Option<&str>,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        take_statement: bool,
        language: &str,
        interface: &str,
    ) -> Result<(commands::Used, ChangeRecord), AddError> {
        let before = self.document.clone();
        let used = apply_pattern(
            &mut self.document,
            view,
            pattern,
            copy,
            goal,
            package,
            values,
            balls,
            choices,
            take_statement,
            language,
            interface,
        )?;
        let command = Command::UsePattern {
            pattern: pattern.to_owned(),
            copy: copy.map(str::to_owned),
            goal: goal.map(str::to_owned),
            package: package.map(str::to_owned),
            values: values.to_vec(),
            balls: balls.to_vec(),
            choices: choices.to_vec(),
            take_statement,
            language: language.to_owned(),
        };
        let record = self.made_giving(before, command, &used.mutation, Some(&used.copy))?;
        Ok((used, record))
    }

    /// The document as [`Session::use_pattern`] would leave it, made on a
    /// copy (W80: the dialog's preview): the session, its document and its
    /// revision are unchanged.
    ///
    /// # Errors
    ///
    /// As [`Session::use_pattern`].
    #[allow(clippy::too_many_arguments)]
    pub fn preview_pattern(
        &self,
        view: &View,
        pattern: &str,
        copy: Option<&str>,
        goal: Option<&str>,
        package: Option<&str>,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        take_statement: bool,
        language: &str,
        interface: &str,
    ) -> Result<(Document, commands::Used), AddError> {
        let mut document = self.document.clone();
        let used = apply_pattern(
            &mut document,
            view,
            pattern,
            copy,
            goal,
            package,
            values,
            balls,
            choices,
            take_statement,
            language,
            interface,
        )?;
        Ok((document, used))
    }

    /// Instantiates the pattern drawn inside the case at the node
    /// `element` (T10; TP17), as [`commands::instantiate`] builds it: the
    /// branch moved into a new pattern package and used on the Goal it hangs
    /// from, one undo step. `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::instantiate`] refuses. The document and the
    /// revision are then unchanged.
    pub fn instantiate(
        &mut self,
        view: &View,
        element: &str,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        language: &str,
    ) -> Result<(commands::Used, ChangeRecord), AddError> {
        let before = self.document.clone();
        let used = apply_instantiate(
            &mut self.document,
            view,
            element,
            values,
            balls,
            choices,
            language,
        )?;
        let command = Command::Instantiate {
            element: element.to_owned(),
            values: values.to_vec(),
            balls: balls.to_vec(),
            choices: choices.to_vec(),
            language: language.to_owned(),
        };
        let record = self.made_giving(before, command, &used.mutation, Some(&used.copy))?;
        Ok((used, record))
    }

    /// The document as [`Session::instantiate`] would leave it, made on a
    /// copy (the dialog's preview): the session, its document and its
    /// revision are unchanged.
    ///
    /// # Errors
    ///
    /// As [`Session::instantiate`].
    pub fn preview_instantiate(
        &self,
        view: &View,
        element: &str,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        language: &str,
    ) -> Result<(Document, commands::Used), AddError> {
        let mut document = self.document.clone();
        let used = apply_instantiate(
            &mut document,
            view,
            element,
            values,
            balls,
            choices,
            language,
        )?;
        Ok((document, used))
    }

    /// Sets the ball of `line` to `multiplicity`, or removes it for `None`
    /// (W55). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_ball`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_multiplicity(
        &mut self,
        view: &View,
        line: Line<'_>,
        multiplicity: Option<MultiplicityKind>,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_ball(&mut self.document, view, line, multiplicity)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetMultiplicity {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            multiplicity,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Adds a choice below the Goal `element` over its support lines
    /// (W83), answering the choice's id.
    ///
    /// # Errors
    ///
    /// What [`commands::add_choice`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_choice(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<(String, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_choice(&mut self.document, view, element)?;
        let command = Command::AddChoice {
            element: element.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added.element, record))
    }

    /// Removes the choice `element` (W85): its alternatives stay.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_choice`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_choice(&mut self, view: &View, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_choice(&mut self.document, view, element)?;
        let command = Command::RemoveChoice {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the pattern package `element` whole (W82).
    ///
    /// # Errors
    ///
    /// What [`commands::remove_pattern`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_pattern(&mut self, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_pattern(&mut self.document, element)?;
        let command = Command::RemovePattern {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }
}
