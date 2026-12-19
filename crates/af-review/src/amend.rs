//! A reviewer's own finding corrected or withdrawn while the review is under
//! way (#997): an agent that filed a finding with a slip in it amends what
//! it says, or withdraws it, until a person acts on it. Neither is silent:
//! an amended finding keeps what it said before, with when and by which
//! client, and a withdrawn one is kept as withdrawn by its reviewer.
//!
//! Which findings an agent may amend, those its session filed in the review
//! it is doing, is the core's to say (`af-api`, MF17); what a person did to
//! a finding is the review's, and refuses here.

use std::collections::BTreeSet;

use af_gsn::view::View;
use serde::{Deserialize, Serialize};

use crate::proposal::ProposalStatus;
use crate::{Case, Finding, NO_PROFILE, NODE_UNKNOWN, Refusal, Review, Status};

/// The finding is resolved: the person acted on it, and it is theirs now.
/// Its id is the argument.
pub const FINDING_RESOLVED: &str = "AF-REVIEW-055";
/// The finding is withdrawn already. Its id is the argument.
pub const FINDING_WITHDRAWN: &str = "AF-REVIEW-056";
/// A proposal that answers the finding is accepted: the person acted on
/// it. The finding's id and the proposal's are the arguments.
pub const FINDING_ANSWERED: &str = "AF-REVIEW-057";
/// Not a refusal: a finding's text names a node identifier that no node of
/// the case has, of a kind the case's identifiers have (`Sn15` where the
/// case has `Sn1` to `Sn12`). The identifier is the argument; the finding
/// is filed or amended as asked.
pub const IDENTIFIER_UNKNOWN: &str = "AF-REVIEW-058";

/// The most earlier texts a finding keeps: the one it was filed with and
/// the latest before each amendment since.
pub const KEPT: usize = 10;

/// What a finding said before an amendment, and who amended it when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Amendment {
    /// When it was amended, by the shell's clock.
    pub at: f64,
    /// The MCP client that amended it, as it names itself.
    pub client: Option<String>,
    pub guidelines: Vec<String>,
    pub pass: Option<String>,
    pub problem: String,
    pub repair: Option<String>,
}

/// What an amendment changes: each part given; a part absent is kept. A
/// repair given blank is taken away.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Amend {
    pub guidelines: Option<Vec<String>>,
    pub problem: Option<String>,
    pub repair: Option<String>,
}

impl Review {
    /// Whether the person acted on finding `id`, so its reviewer may no
    /// longer amend or withdraw it: refused with [`FINDING_RESOLVED`],
    /// [`FINDING_WITHDRAWN`] or [`FINDING_ANSWERED`], or
    /// [`crate::FINDING_UNKNOWN`] for none.
    pub fn amendable(&self, id: &str) -> Result<(), Refusal> {
        let index = self.index(id)?;
        match &self.findings[index].status {
            Status::Open => {}
            Status::Resolved { .. } => {
                return Err(Refusal::new(FINDING_RESOLVED, vec![id.to_owned()]));
            }
            Status::Withdrawn { .. } => {
                return Err(Refusal::new(FINDING_WITHDRAWN, vec![id.to_owned()]));
            }
        }
        if let Some(proposal) = self.proposals.iter().find(|proposal| {
            proposal.answers.as_deref() == Some(id)
                && matches!(proposal.status, ProposalStatus::Accepted { .. })
        }) {
            return Err(Refusal::new(
                FINDING_ANSWERED,
                vec![id.to_owned(), proposal.id.clone()],
            ));
        }
        Ok(())
    }

    /// Its reviewer amends finding `id` (#997) through the MCP `client`:
    /// what it says is changed as `amend` asks, and what it said before is
    /// kept with `at` and `client`. Guidelines given are checked as
    /// [`Review::edit`] checks them, against the node as it is now. Taken
    /// while a proposal is open, as an agent's filing is (AU5). A change of
    /// nothing changes nothing, and keeps nothing.
    ///
    /// # Errors
    ///
    /// What [`Review::amendable`] refuses; [`crate::NO_PROBLEM`] for a
    /// blank problem; for guidelines, what [`Review::edit`] refuses, so
    /// `AF-REVIEW-060` for more than one, given or, none given, cited.
    pub fn amend_by(
        &mut self,
        case: Case<'_>,
        id: &str,
        amend: Amend,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.amendable(id)?;
        let index = self.index(id)?;
        let finding = &self.findings[index];
        // A finding cites one guideline (D1): one citing several, from
        // before SCCG 0.12, is amended to cite one (D2).
        crate::one(amend.guidelines.as_ref().unwrap_or(&finding.guidelines))?;
        let (guidelines, pass, version) = match &amend.guidelines {
            Some(asked)
                if asked.iter().collect::<BTreeSet<_>>()
                    != finding.guidelines.iter().collect::<BTreeSet<_>>() =>
            {
                let at_node = case
                    .node(&finding.node)
                    .ok_or_else(|| Refusal::new(NODE_UNKNOWN, vec![finding.node.clone()]))?;
                if af_sccg::role(case.view, at_node).is_none() {
                    return Err(Refusal::new(NO_PROFILE, vec![finding.node.clone()]));
                }
                let (guidelines, pass) = crate::checked(case, at_node, asked)?;
                (guidelines, pass, case.catalogue.sccg_version.clone())
            }
            _ => (
                finding.guidelines.clone(),
                finding.pass.clone(),
                finding.sccg_version.clone(),
            ),
        };
        let problem = match &amend.problem {
            Some(problem) => crate::problem(problem)?,
            None => finding.problem.clone(),
        };
        let repair = match &amend.repair {
            Some(repair) => crate::text(Some(repair)),
            None => finding.repair.clone(),
        };
        if finding.guidelines == guidelines
            && finding.problem == problem
            && finding.repair == repair
        {
            return Ok(&self.findings[index]);
        }
        let finding = &mut self.findings[index];
        let was = Amendment {
            at,
            client: crate::client_of(client),
            guidelines: std::mem::replace(&mut finding.guidelines, guidelines),
            pass: std::mem::replace(&mut finding.pass, pass),
            problem: std::mem::replace(&mut finding.problem, problem),
            repair: std::mem::replace(&mut finding.repair, repair),
        };
        finding.amended.push(was);
        // The one it was filed with, and the latest before each since.
        if finding.amended.len() > KEPT {
            finding.amended.remove(1);
        }
        finding.sccg_version = version;
        finding.edited_at = Some(at);
        finding.still_applies = None;
        finding.no_longer_applies = None;
        self.revision += 1;
        self.unmark(index);
        Ok(&self.findings[index])
    }

    /// Its reviewer withdraws finding `id` (#997), through the MCP client it
    /// was filed by: kept, withdrawn at `at`, never counted open again.
    /// Taken while a proposal is open, as an agent's filing is (AU5).
    ///
    /// # Errors
    ///
    /// What [`Review::amendable`] refuses.
    pub fn withdraw_by(&mut self, id: &str, at: f64) -> Result<&Finding, Refusal> {
        self.amendable(id)?;
        let index = self.index(id)?;
        let finding = &mut self.findings[index];
        finding.status = Status::Withdrawn { at };
        finding.still_applies = None;
        finding.no_longer_applies = None;
        self.revision += 1;
        Ok(&self.findings[index])
    }

    /// Whether it holds a finding amended or withdrawn: what the report's
    /// version 11 and the recovery copy's version 14 hold, and earlier ones
    /// do not.
    pub fn holds_amendments(&self) -> bool {
        self.findings.iter().any(Finding::amended_or_withdrawn)
    }
}

impl Finding {
    /// Whether it was amended or withdrawn by its reviewer (#997).
    pub fn amended_or_withdrawn(&self) -> bool {
        !self.amended.is_empty() || matches!(self.status, Status::Withdrawn { .. })
    }
}

/// The node identifiers `texts` name that no node of `view` has, of a kind
/// its identifiers have (#997, [`IDENTIFIER_UNKNOWN`]): a word of letters
/// then digits, its letters those some identifier starts with, as `Sn` of
/// `Sn11`. Each once, in the order named.
pub fn unknown_identifiers(view: &View, texts: &[&str]) -> Vec<String> {
    let split = |word: &str| -> Option<(String, String)> {
        let digits = word.trim_start_matches(|each: char| each.is_ascii_alphabetic());
        let letters = &word[..word.len() - digits.len()];
        // Digits, perhaps in parts: G1, or G1.2 as hierarchical numbering
        // writes it.
        (!letters.is_empty()
            && !digits.is_empty()
            && digits
                .split('.')
                .all(|part| !part.is_empty() && part.chars().all(|each| each.is_ascii_digit())))
        .then(|| (letters.to_owned(), digits.to_owned()))
    };
    // An identifier of a module's node is written `[Module]G1`.
    let bare = |identifier: &str| -> String {
        identifier
            .rsplit_once(']')
            .map_or(identifier, |(_, bare)| bare)
            .to_owned()
    };
    let identifiers: BTreeSet<String> = view
        .nodes
        .iter()
        .map(|node| bare(&node.identifier))
        .collect();
    let kinds: BTreeSet<String> = identifiers
        .iter()
        .filter_map(|identifier| split(identifier).map(|(letters, _)| letters))
        .collect();
    let mut unknown: Vec<String> = Vec::new();
    for text in texts {
        // A dot within a word is part of it; one that ends it ends a
        // sentence.
        for word in text.split(|each: char| !each.is_ascii_alphanumeric() && each != '.') {
            let word = word.trim_matches('.');
            if let Some((letters, _)) = split(word)
                && kinds.contains(&letters)
                && !identifiers.contains(word)
                && !unknown.iter().any(|each| each == word)
            {
                unknown.push(word.to_owned());
            }
        }
    }
    unknown
}
