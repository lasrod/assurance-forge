//! Challenges and assurance claim points.

use crate::Session;
use crate::command::Command;
use crate::record::{ChangeRecord, Touched};
use af_gsn::commands::{self, AcpKind, AddError, Added, Challenged, Line, TextField, TextSet};
use af_gsn::view::View;
use af_gsn::{ElementKind, view as gsn_view};
use sacm::model::Document;

/// What [`Session::challenge_refuted`] made (CR8): by their SACM ids, the
/// counter goal stating the doubt, the counter goal stating why it does not
/// hold, and the first one's counter relationship, which the second
/// challenges and which is marked defeated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refuted {
    pub counter_goal: String,
    pub countered_by: String,
    pub relationship: String,
}

impl Session {
    /// Challenges `at` with a new element of `kind`, a Goal or a Solution
    /// (W29 to W31), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`] refuses; the document and the revision
    /// are then unchanged.
    pub fn challenge(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        kind: ElementKind,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::challenge(&mut self.document, view, at, kind)?;
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind,
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Challenges `at` with a new counter goal (W29 to W31) whose statement
    /// is `statement`, in `language`, as one command undo takes back: a
    /// challenge recorded in the case (CR7 of
    /// `docs/roadmap/challenge-round.md`). It is recorded as the
    /// [`Command::Challenge`] that made the counter goal, and the record
    /// lists the statement written with it.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`] refuses, then what [`commands::set_text`]
    /// refuses of the new counter goal; the document and the revision are
    /// then unchanged.
    pub fn challenge_stated(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        language: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::challenge(&mut self.document, view, at, ElementKind::Goal)?;
        let now = gsn_view::view(&self.document, language);
        let set = match commands::set_text(
            &mut self.document,
            &now,
            &added.element,
            TextField::Statement,
            statement,
            language,
        ) {
            Ok(set) => set,
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let mut touched = Touched::of(&added.mutation);
        if let TextSet::Changed(mutation) = &set {
            touched.and(mutation);
        }
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind: ElementKind::Goal,
        };
        let record = self.made_touched(before, command, touched, None)?;
        Ok((added, record))
    }

    /// A refuted challenge recorded in the case (CR8 of
    /// `docs/roadmap/challenge-round.md`), as one command undo takes back:
    /// the counter goal stating the doubt, `statement`, on `at`, as
    /// [`Session::challenge_stated`] makes it (W29 to W31); a second counter
    /// goal stating why it does not hold, `refutation`, challenging the
    /// first one's challenge line (W29 on a line; GSN v3 §1:6.3.13,
    /// §1:6.3.14); and that line marked defeated (W87), which DF6 allows
    /// because the second challenges it. It is recorded as the
    /// [`Command::Challenge`] that made the first counter goal, as
    /// `challenge_stated` records one, and the record lists all it changed.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`], [`commands::set_text`] or
    /// [`commands::set_defeated`] refuses at any of its steps; the document
    /// and the revision are then unchanged.
    pub fn challenge_refuted(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        refutation: &str,
        language: &str,
    ) -> Result<(Refuted, ChangeRecord), AddError> {
        let before = self.document.clone();
        let made = self.refuted_in(view, at, statement, refutation, language);
        let (refuted, touched) = match made {
            Ok(made) => made,
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind: ElementKind::Goal,
        };
        let record = self.made_touched(before, command, touched, None)?;
        Ok((refuted, record))
    }

    /// The steps of [`Session::challenge_refuted`], each on the view of the
    /// document as the step before left it; the caller restores the
    /// document when one is refused.
    fn refuted_in(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        refutation: &str,
        language: &str,
    ) -> Result<(Refuted, Touched), AddError> {
        let stated = |document: &mut Document, id: &str, text: &str| {
            let now = gsn_view::view(document, language);
            commands::set_text(document, &now, id, TextField::Statement, text, language)
        };
        let doubt = commands::challenge(&mut self.document, view, at, ElementKind::Goal)?;
        let mut touched = Touched::of(&doubt.mutation);
        if let TextSet::Changed(mutation) = stated(&mut self.document, &doubt.element, statement)? {
            touched.and(&mutation);
        }
        // The first counter goal's challenge line: the first line of the
        // counter relationship it is the source of (W29's rule).
        let now = gsn_view::view(&self.document, language);
        let relationship = now
            .edges
            .iter()
            .find(|edge| edge.kind == gsn_view::EdgeKind::Challenge && edge.from == doubt.element)
            .map(|edge| edge.relationship.clone())
            .ok_or(AddError::Refused(commands::Refusal::NotANode))?;
        let (from, to) = now
            .edges
            .iter()
            .find(|edge| edge.relationship == relationship)
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .ok_or(AddError::Refused(commands::Refusal::NotANode))?;
        let line = Challenged::Line {
            relationship: &relationship,
            from: &from,
            to: &to,
        };
        let counter = commands::challenge(&mut self.document, &now, line, ElementKind::Goal)?;
        touched.and(&counter.mutation);
        if let TextSet::Changed(mutation) =
            stated(&mut self.document, &counter.element, refutation)?
        {
            touched.and(&mutation);
        }
        let now = gsn_view::view(&self.document, language);
        if let TextSet::Changed(mutation) =
            commands::set_defeated(&mut self.document, &now, line, true)?
        {
            touched.and(&mutation);
        }
        Ok((
            Refuted {
                counter_goal: doubt.element,
                countered_by: counter.element,
                relationship,
            },
            touched,
        ))
    }

    /// Adds an assurance claim point of `kind` to `line` (W33, W34), as one
    /// command.
    ///
    /// # Errors
    ///
    /// What [`commands::add_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_acp(
        &mut self,
        view: &View,
        line: Line<'_>,
        kind: AcpKind,
        package_name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_acp(&mut self.document, view, line, kind, package_name)?;
        let command = Command::AddAcp {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            kind,
            package_name: package_name.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Names the goal `claim`, the top goal of another argument package, as
    /// an assurance claim point of `line` (W36), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::link_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn link_acp(
        &mut self,
        view: &View,
        line: Line<'_>,
        claim: &str,
    ) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::link_acp(&mut self.document, view, line, claim)?;
        let command = Command::LinkAcp {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            claim: claim.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the ACP that `relationship` carries for the Claim `claim`,
    /// with its description, and with its confidence argument when
    /// `with_argument` (W35). `view` is the view of the document as it is.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_acp(
        &mut self,
        view: &View,
        relationship: &str,
        claim: &str,
        with_argument: bool,
    ) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation =
            commands::remove_acp(&mut self.document, view, relationship, claim, with_argument)?;
        let command = Command::RemoveAcp {
            relationship: relationship.to_owned(),
            claim: claim.to_owned(),
            with_argument,
        };
        Ok(self.made(before, command, &mutation)?)
    }
}
