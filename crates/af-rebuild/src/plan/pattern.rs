//! A pattern file's part of the plan (R24, R33): its description, set in
//! Pattern Properties (W77), and each element's participant text (W78). Its
//! notation is the marks' and the choices', which a pattern file takes and a
//! case refuses (AF-EDIT-069).

use af_gsn::commands::TextField;
use af_gsn::pattern::{Carrier, PatternTopic};
use af_session::Command;

use super::{Made, Planner, Why};
use crate::texts::{self, ENGLISH};

impl Planner<'_> {
    /// Each topic of the pattern's description but its name and its intent,
    /// which are the root's name and description ([`Planner::case`]).
    pub(super) fn pattern_topics(&mut self) {
        let Some(root) = self.document.roots().next().filter(|_| self.pattern) else {
            return;
        };
        for topic in PatternTopic::ALL {
            let key = match topic.carrier() {
                Carrier::Name | Carrier::Description => continue,
                Carrier::Text(key) | Carrier::Translated(key) => key,
            };
            if texts::tag_names_a_term(root, key) {
                self.a_term(format!("term pattern {topic:?}"));
            }
            for (language, mut values) in texts::tag(root, key) {
                let one = matches!(topic.carrier(), Carrier::Text(_));
                self.step(
                    format!("pattern {topic:?}@{}", texts::language_key(&language)),
                    Command::SetPatternText {
                        topic,
                        text: values.remove(0),
                        // An identifier and a version are in no language.
                        language: if one { ENGLISH.to_owned() } else { language },
                    },
                    Made::Nothing,
                );
            }
        }
    }

    /// A text of the pattern's that is a term (L8), not written as text.
    pub(super) fn a_term(&mut self, construct: String) {
        self.unplanned(
            construct,
            Why::NoCommand,
            "a text that is a term (an ExpressionLangString, L8): every edit writes a plain text",
        );
    }

    pub(super) fn participant(&mut self, id: &str) {
        if texts::participant_names_a_term(self.document, id) {
            self.a_term(format!("term participant {id}"));
        }
        for (language, mut values) in texts::participant(self.document, id) {
            self.step(
                format!("participant@{} {id}", texts::language_key(&language)),
                Command::SetText {
                    element: id.to_owned(),
                    field: TextField::Participant,
                    text: values.remove(0),
                    language,
                },
                Made::Nothing,
            );
        }
    }
}
