//! A pattern's parameter declared (W79 in
//! `docs/standards/sacm-gsn-mapping.md`): the inverse of R34. And the
//! repairs of the pattern file's checks (`crate::parameters`, TP8).
//!
//! The pattern templates plan's TP5: a parameter is a token in a text,
//! declared by an abstract `Term` (SACM 2.3 §10.11) in the pattern's
//! `TerminologyPackage`, whose `value` is the token with its braces and whose
//! definition says what it means. Declaring one is one `sacm::edit::batch`
//! and one undo step, made from Pattern Properties, from the problem list's
//! repair, and by `propose` (TP18). Its definition is then set, and an
//! unused one removed, by the glossary's own commands (W41, W43).
//!
//! A case declares no parameter: its terms are concrete, and a token in a
//! case is plain text (AF-EDIT-091).

use std::cell::OnceCell;
use std::collections::HashSet;

use sacm::edit::{
    self, BatchError, BatchMutation, CreateDescription, CreateTerm, CreateTerminologyPackage,
    SetFlag,
};
use sacm::model::{Document, ElementKind as SacmKind, Flag, LangString};

use super::{AddError, Refusal, Repair, uninstantiated_change};
use crate::parameters::{PatternFinding, PatternRule, tokens_used};
use crate::pattern::is_pattern;
use crate::view::View;
use af_terms::text::DEFAULT_LANGUAGE;
use af_terms::tokens::is_token;

/// What a declaration made: the abstract term, and the batch.
#[derive(Clone, Debug)]
pub struct Declared {
    /// The SACM id of the `Term` made.
    pub term: String,
    pub mutation: BatchMutation,
}

/// Why `token` cannot be declared a parameter of `document` (W79), or
/// `None` when it can: [`Refusal::ParameterPatternOnly`] in a case,
/// [`Refusal::NotAToken`] for a text that is not one token in curly
/// brackets, without the space around it, and [`Refusal::TokenTaken`] where
/// a term of the file is written so already.
pub fn declaration_refusal(document: &Document, token: &str) -> Option<Refusal> {
    Declarations::new(document).refusal(token)
}

/// Why each of many tokens cannot be declared, as [`declaration_refusal`]
/// says of one: the texts of the file's terms are read once for them all.
pub struct Declarations<'a> {
    document: &'a Document,
    written: OnceCell<HashSet<&'a str>>,
}

impl<'a> Declarations<'a> {
    pub fn new(document: &'a Document) -> Self {
        Self {
            document,
            written: OnceCell::new(),
        }
    }

    /// [`declaration_refusal`] of `token`.
    pub fn refusal(&self, token: &str) -> Option<Refusal> {
        if !is_pattern(self.document) {
            return Some(Refusal::ParameterPatternOnly);
        }
        let token = token.trim();
        if !is_token(token) {
            return Some(Refusal::NotAToken);
        }
        self.written
            .get_or_init(|| {
                self.document
                    .elements()
                    .filter(|element| {
                        matches!(element.kind(), SacmKind::Term | SacmKind::Expression)
                    })
                    .filter_map(|element| element.value())
                    .collect()
            })
            .contains(token)
            .then_some(Refusal::TokenTaken)
    }
}

/// W79: declares `token`, without the space around it, a parameter of the
/// pattern: an abstract `Term` written `token`, named so as W16 names a
/// new element (SACM 2.3 §8.6 gives every element a name), its
/// `definition`, when not empty, its first description as W41 makes one, in
/// the file's first `TerminologyPackage`; with none, in one made in its
/// first root, named `new_package_name` as W40 names one. A definition
/// first written is tagged `en`, as W17 tags a first text.
///
/// # Errors
///
/// What [`declaration_refusal`] says, as [`AddError::Refused`];
/// [`AddError::Edit`] for a text a file cannot hold.
pub fn declare_parameter(
    document: &mut Document,
    token: &str,
    definition: &str,
    new_package_name: &str,
) -> Result<Declared, AddError> {
    if let Some(refusal) = declaration_refusal(document, token) {
        return Err(AddError::Refused(refusal));
    }
    let token = token.trim().to_owned();
    let definition = definition.trim().to_owned();
    let package = document
        .elements()
        .find(|element| element.kind() == SacmKind::TerminologyPackage)
        .map(|package| package.id().clone());
    let root = document
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage)
        .map(|root| root.id().clone());
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match package {
            Some(package) => package,
            None => {
                let name = new_package_name.trim();
                let name = if name.is_empty() {
                    LangString::default()
                } else {
                    LangString::new(name).with_lang(DEFAULT_LANGUAGE)
                };
                let created = tx.apply(match root {
                    Some(root) => CreateTerminologyPackage::new(root, name),
                    None => CreateTerminologyPackage::root(name),
                })?;
                created.created_ids()[0].clone()
            }
        };
        // SACM 2.3 §8.6: every element has a name; the token is its own.
        let name = LangString::new(&token).with_lang(DEFAULT_LANGUAGE);
        let created = tx.apply(CreateTerm::new(package, name, &token))?;
        let term = created.created_ids()[0].clone();
        tx.apply(SetFlag::new(term.clone(), Flag::IsAbstract, true))?;
        if !definition.is_empty() {
            tx.apply(CreateDescription::new(
                term.clone(),
                LangString::new(&definition).with_lang(DEFAULT_LANGUAGE),
            ))?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    // The batch made one Term: the parameter.
    let Some(term) = mutation
        .created_ids()
        .iter()
        .find(|id| {
            document
                .get(id.as_str())
                .is_some_and(|element| element.kind() == SacmKind::Term)
        })
        .map(|id| id.as_str().to_owned())
    else {
        unreachable!("W79's batch makes its Term or is refused");
    };
    Ok(Declared { term, mutation })
}

/// The repairs of the pattern check `finding`, of `document` whose view is
/// `view`, in the order offered: a token declared (AF-GSN-027, W79), an
/// unused parameter removed (AF-GSN-028, W43), and a node marked
/// uninstantiated (AF-GSN-029, W54), each with why it cannot be made here.
/// A parameter whose token a text of the file still uses, drawn or not,
/// is not removed (AF-TERM-009), whatever the view found: a removal would
/// leave the token undeclared.
/// None for the top, the identifier and the description (AF-GSN-030 to
/// 032), nor for a token left in an instance (AF-GSN-033): which node goes,
/// or what the text says, is the author's.
pub fn pattern_repairs(document: &Document, view: &View, finding: &PatternFinding) -> Vec<Repair> {
    PatternRepairs::new(document, view).of(finding)
}

/// The repairs of many pattern checks, as [`pattern_repairs`] gives those
/// of one: what they read of the whole file is read once for them all.
pub struct PatternRepairs<'a> {
    document: &'a Document,
    view: &'a View,
    declarations: Declarations<'a>,
    used: OnceCell<HashSet<&'a str>>,
}

impl<'a> PatternRepairs<'a> {
    pub fn new(document: &'a Document, view: &'a View) -> Self {
        Self {
            document,
            view,
            declarations: Declarations::new(document),
            used: OnceCell::new(),
        }
    }

    /// [`pattern_repairs`] of `finding`.
    pub fn of(&self, finding: &PatternFinding) -> Vec<Repair> {
        let (document, view) = (self.document, self.view);
        let argument = finding.argument.as_ref().map(|(_, value)| value.clone());
        match finding.rule {
            PatternRule::UndeclaredToken => argument
                .map(|token| Repair::DeclareParameter {
                    refusal: self.declarations.refusal(&token),
                    token,
                })
                .into_iter()
                .collect(),
            PatternRule::UnusedParameter => finding
                .elements
                .first()
                .zip(argument)
                .map(|(term, token)| Repair::RemoveParameter {
                    term: term.clone(),
                    refusal: if self
                        .used
                        .get_or_init(|| tokens_used(document))
                        .contains(token.as_str())
                    {
                        Some(af_terms::edit::Refusal::InUse)
                    } else {
                        af_terms::edit::term_removal(document, term)
                    },
                    token,
                })
                .into_iter()
                .collect(),
            PatternRule::TokenOnConcrete => finding
                .elements
                .first()
                .map(|element| Repair::MarkUninstantiated {
                    element: element.clone(),
                    refusal: uninstantiated_change(document, view, element, true).err(),
                })
                .into_iter()
                .collect(),
            PatternRule::TopNotOneGoal
            | PatternRule::NotIdentified
            | PatternRule::NotDescribed
            | PatternRule::TokenInInstance => Vec::new(),
        }
    }
}
