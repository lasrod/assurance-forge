//! Per-guideline assessments (G5 and D3 of `docs/roadmap/sccg-0.12.md`): a
//! pass of a node's review assesses each of its guidelines once, as SCCG's
//! `review_result` has it, with one of four codes.
//!
//! - `finding`: an open finding of the node cites the guideline. It is never
//!   recorded here: filing the finding is its assessment.
//! - `no_finding`, `not_applicable`: recorded one by one with
//!   [`Review::assess`], or, for every guideline of a pass not assessed
//!   otherwise, by the pass's mark that it found nothing (PK7), which stays
//!   the shorthand for `no_finding`.
//! - `cannot_judge`: recorded with the data package that stopped it and
//!   a specific reason, so a person can tell missing data
//!   from a clean result.
//!
//! A pass is completed when each of its guidelines is assessed, and clean
//! only when none is `finding` or `cannot_judge` ([`PassCoverage`]). An
//! assessment is stale when its node changes, as a mark is, and a stale one
//! assesses nothing.

use std::collections::{BTreeSet, HashMap, HashSet};

use af_gsn::view::Node;
use af_sccg::{role, roles};
use serde::{Deserialize, Serialize};

use crate::{
    Case, FiledAgainst, Finding, Mark, NodeNow, Refusal, Review, State, checked, client_of,
    pass_state_now, text,
};

/// A code an assessment does not record: one SCCG does not publish, or
/// `finding`, which is recorded by filing the finding. The code is the
/// argument.
pub const ASSESSMENT_CODE_UNKNOWN: &str = "AF-REVIEW-068";
/// `cannot_judge` without the package that stopped it and a reason, or a
/// package or reason given with another code. The guideline is the argument.
pub const CANNOT_JUDGE_PACKAGE: &str = "AF-REVIEW-069";
/// A package outside the profile’s supporting packages:
/// the package is the argument.
pub const PACKAGE_UNKNOWN: &str = "AF-REVIEW-070";
/// The guideline has an open finding on the node, which is its assessment:
/// the guideline and the finding's id are the arguments.
pub const GUIDELINE_HAS_FINDING: &str = "AF-REVIEW-071";
/// No assessment of the guideline on the node: the node and the guideline
/// are the arguments.
pub const ASSESSMENT_UNKNOWN: &str = "AF-REVIEW-072";
/// A guideline assessed twice in one call: the guideline is the argument.
pub const GUIDELINE_TWICE: &str = "AF-REVIEW-073";
/// Nothing to assess was given.
pub const NOTHING_ASSESSED: &str = "AF-REVIEW-074";

/// The codes an assessment records; `finding` is a finding filed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    NoFinding,
    NotApplicable,
    CannotJudge,
}

impl Code {
    /// The code SCCG's word names, if an assessment records it.
    pub fn read(word: &str) -> Option<Self> {
        match word {
            "no_finding" => Some(Self::NoFinding),
            "not_applicable" => Some(Self::NotApplicable),
            "cannot_judge" => Some(Self::CannotJudge),
            _ => None,
        }
    }

    /// SCCG's word for it.
    pub fn word(self) -> &'static str {
        match self {
            Self::NoFinding => "no_finding",
            Self::NotApplicable => "not_applicable",
            Self::CannotJudge => "cannot_judge",
        }
    }
}

/// What stopped a `cannot_judge`: the data package, by the catalogue's id,
/// the reason and, only in legacy reports, a state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CannotJudge {
    pub package: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One guideline of a node assessed (D3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    /// The node's SACM id.
    pub node: String,
    /// The pass of the node's profile the guideline is in; `None` where the
    /// profile has no passes.
    pub pass: Option<String>,
    pub guideline: String,
    pub code: Code,
    /// For `cannot_judge`, and only for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot_judge: Option<CannotJudge>,
    /// Who assessed it, if they gave a name.
    pub by: Option<String>,
    pub at: f64,
    /// The catalogue's version the guideline is of.
    pub sccg_version: String,
    pub filed_against: FiledAgainst,
    /// The MCP client that recorded it for its user's agent (MF8); `None`
    /// for a person's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// The packet it was judged from (#1834): the number of one of the
    /// review's snapshots; `None` for a person's, and for one filed before
    /// it was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet: Option<u32>,
}

/// One guideline to assess, as asked: the code by SCCG's word, checked by
/// the core.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assess {
    pub guideline: String,
    pub code: String,
    /// For `cannot_judge`: the package that stopped it.
    pub package: Option<String>,
    /// For `cannot_judge`, why.
    pub reason: Option<String>,
}

/// How a guideline of a pass stands (D3): SCCG's four codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Assessed {
    Finding,
    NoFinding,
    NotApplicable,
    CannotJudge,
}

impl From<Code> for Assessed {
    fn from(code: Code) -> Self {
        match code {
            Code::NoFinding => Self::NoFinding,
            Code::NotApplicable => Self::NotApplicable,
            Code::CannotJudge => Self::CannotJudge,
        }
    }
}

/// A guideline of a pass, and how it stands; `None` while not assessed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Covered {
    pub guideline: String,
    pub assessed: Option<Assessed>,
}

/// A pass of a node's review, each of its guidelines with how it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PassCoverage {
    /// `None` where the profile has no passes.
    pub pass: Option<String>,
    /// In the pass's order.
    pub guidelines: Vec<Covered>,
    /// The numbers of the packets its guidelines were judged from (#1834):
    /// of the mark and the assessments that count, not of an open finding,
    /// which stays from review to review.
    pub packets: BTreeSet<u32>,
}

impl PassCoverage {
    /// How many of its guidelines are assessed.
    pub fn assessed(&self) -> usize {
        self.guidelines
            .iter()
            .filter(|each| each.assessed.is_some())
            .count()
    }

    /// Whether each of its guidelines is assessed: SCCG's `completed`,
    /// `cannot_judge` included.
    pub fn completed(&self) -> bool {
        self.guidelines.iter().all(|each| each.assessed.is_some())
    }

    /// Completed, with no guideline `finding` or `cannot_judge`: what the
    /// review of the pass found nothing in, on data it could judge.
    pub fn clean(&self) -> bool {
        self.guidelines.iter().all(|each| {
            matches!(
                each.assessed,
                Some(Assessed::NoFinding | Assessed::NotApplicable)
            )
        })
    }
}

impl Review {
    /// The guidelines assessed one by one, in the order assessed (D3).
    pub fn assessments(&self) -> &[Assessment] {
        &self.assessments
    }

    /// Assesses guidelines of `node` (D3), by `by`, each one in its pass: an
    /// assessment of a guideline assessed before takes its place. Refused,
    /// with nothing assessed, while a proposal is open, or if any one is
    /// refused ([`Review::assess_by`]).
    pub fn assess(
        &mut self,
        case: Case<'_>,
        node: &str,
        asked: &[Assess],
        by: Option<&str>,
        at: f64,
    ) -> Result<(), Refusal> {
        self.not_proposing(crate::PROPOSING)?;
        self.assess_by(case, node, asked, by, None, at)
    }

    /// [`Review::assess`] for an agent: each assessment names the MCP
    /// `client` that recorded it (MF8). Taken while a proposal is open, as
    /// a mark is (AU5).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-074` for none; for each: what a finding's guideline is
    /// refused with (unknown, retired, not in the node's profile),
    /// `AF-REVIEW-073` for one given twice, `AF-REVIEW-068` for a code an
    /// assessment does not record, `AF-REVIEW-069` for a `cannot_judge`
    /// without its package and reason or another code with them,
    /// `AF-REVIEW-070` for a package outside the profile’s supporting data,
    /// and `AF-REVIEW-071` for a guideline an open finding of the node
    /// cites.
    pub fn assess_by(
        &mut self,
        case: Case<'_>,
        node: &str,
        asked: &[Assess],
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<(), Refusal> {
        let made = self.assessed(case, node, asked, by, client, at)?;
        for assessment in made {
            match self.assessments.iter().position(|each| {
                each.node == assessment.node && each.guideline == assessment.guideline
            }) {
                Some(index) => self.assessments[index] = assessment,
                None => self.assessments.push(assessment),
            }
        }
        self.drop_superseded(case, node);
        self.revision += 1;
        Ok(())
    }

    /// Whether [`Review::assess_by`] would take `asked` on `node`, refused
    /// with the same code if not, assessing nothing: for what is filed with
    /// a node's findings, all or none (#1924).
    ///
    /// # Errors
    ///
    /// As [`Review::assess_by`].
    pub fn may_assess_by(
        &self,
        case: Case<'_>,
        node: &str,
        asked: &[Assess],
    ) -> Result<(), Refusal> {
        self.assessed(case, node, asked, None, None, 0.0)
            .map(|_| ())
    }

    /// Drops what was filed of `node` as it was, in each pass reviewed
    /// again: once each guideline of a pass is assessed of the node as it
    /// is, an earlier mark or assessment of the pass says nothing more, and
    /// would keep the node changed since its review. With every pass
    /// reviewed again, what names a pass the node no longer has goes too.
    pub(crate) fn drop_superseded(&mut self, case: Case<'_>, node: &str) {
        let Some(at_node) = case.node(node) else {
            return;
        };
        let now = NodeNow::of(case, at_node, role(case.view, at_node));
        let Some(passes) = coverage_now(case, &now, &Filed::of(self, |id| id == node)) else {
            return;
        };
        let whole = passes.iter().all(PassCoverage::completed);
        let again = |pass: Option<&str>| {
            whole
                || passes
                    .iter()
                    .any(|each| each.pass.as_deref() == pass && each.completed())
        };
        self.marks.retain(|mark| {
            mark.node != node
                || !again(mark.pass.as_deref())
                || pass_state_now(
                    case,
                    &now,
                    mark.pass.as_deref(),
                    &mark.sccg_version,
                    &mark.filed_against,
                ) == State::Current
        });
        self.assessments.retain(|each| {
            each.node != node
                || !again(each.pass.as_deref())
                || assessment_state_now(case, &now, each) == State::Current
        });
    }

    /// The guidelines of `node` that an open finding is the assessment of
    /// ([`Review::coverage`]): [`Review::assess_by`] refuses each.
    pub fn found_of(&self, case: Case<'_>, node: &str) -> HashSet<String> {
        let Some(at_node) = case.node(node) else {
            return HashSet::new();
        };
        let now = NodeNow::of(case, at_node, role(case.view, at_node));
        (self.findings.iter())
            .filter(|finding| finding.node == node && finding.is_open_in(case.view))
            .flat_map(|finding| judged_by(&now, finding).cloned())
            .collect()
    }

    /// The passes assessed one guideline at a time that no mark is on, each
    /// with its assessments: with the marks, the checks the review holds.
    pub fn assessed_passes(&self) -> Vec<Vec<&Assessment>> {
        let marked: HashSet<(&str, Option<&str>)> = self
            .marks
            .iter()
            .map(|mark| (mark.node.as_str(), mark.pass.as_deref()))
            .collect();
        let mut at: HashMap<(&str, Option<&str>), usize> = HashMap::new();
        let mut passes: Vec<Vec<&Assessment>> = Vec::new();
        for each in &self.assessments {
            let key = (each.node.as_str(), each.pass.as_deref());
            if marked.contains(&key) {
                continue;
            }
            let index = *at.entry(key).or_insert_with(|| {
                passes.push(Vec::new());
                passes.len() - 1
            });
            passes[index].push(each);
        }
        passes
    }

    /// The assessments `asked` would make, checked, or the first refusal.
    fn assessed(
        &self,
        case: Case<'_>,
        node: &str,
        asked: &[Assess],
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<Vec<Assessment>, Refusal> {
        let at_node = case.node(node).ok_or_else(|| case.not_a_node(node))?;
        let filed_against = FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(crate::NO_PROFILE, vec![node.to_owned()]))?;
        if asked.is_empty() {
            return Err(Refusal::new(NOTHING_ASSESSED, Vec::new()));
        }
        let now = NodeNow::of(case, at_node, role(case.view, at_node));
        let mut made: Vec<Assessment> = Vec::with_capacity(asked.len());
        for each in asked {
            let (_, pass) = checked(case, at_node, std::slice::from_ref(&each.guideline))?;
            if made.iter().any(|done| done.guideline == each.guideline) {
                return Err(Refusal::new(GUIDELINE_TWICE, vec![each.guideline.clone()]));
            }
            let code = Code::read(each.code.trim())
                .ok_or_else(|| Refusal::new(ASSESSMENT_CODE_UNKNOWN, vec![each.code.clone()]))?;
            let package = text(each.package.as_deref());
            let reason = text(each.reason.as_deref());
            let cannot_judge = match (code, package, reason) {
                (Code::CannotJudge, Some(package), Some(reason)) => {
                    let package = package.trim().to_owned();
                    let profile = af_sccg::role(case.view, at_node)
                        .and_then(|role| af_sccg::profile_of(case.catalogue, role));
                    if !profile.is_some_and(|profile| profile.supports(case.catalogue, &package)) {
                        return Err(Refusal::new(PACKAGE_UNKNOWN, vec![package]));
                    }
                    Some(CannotJudge {
                        package,
                        state: None,
                        reason: Some(reason.trim().to_owned()),
                    })
                }
                (Code::CannotJudge, _, _) => {
                    return Err(Refusal::new(
                        CANNOT_JUDGE_PACKAGE,
                        vec![each.guideline.clone()],
                    ));
                }
                (_, None, None) if each.reason.is_none() && each.package.is_none() => None,
                _ => {
                    return Err(Refusal::new(
                        CANNOT_JUDGE_PACKAGE,
                        vec![each.guideline.clone()],
                    ));
                }
            };
            if let Some(open) = self.findings.iter().find(|finding| {
                finding.node == node
                    && judged_by(&now, finding).any(|id| *id == each.guideline)
                    && finding.is_open_in(case.view)
            }) {
                return Err(Refusal::new(
                    GUIDELINE_HAS_FINDING,
                    vec![each.guideline.clone(), open.id.clone()],
                ));
            }
            made.push(Assessment {
                node: node.to_owned(),
                pass,
                guideline: each.guideline.clone(),
                code,
                cannot_judge,
                by: text(by),
                at,
                sccg_version: case.catalogue.sccg_version.clone(),
                filed_against: filed_against.clone(),
                client: client_of(client),
                packet: None,
            });
        }
        Ok(made)
    }

    /// Removes the assessment of `guideline` on `node`, which is then not
    /// assessed, unless a mark of its pass says it found nothing.
    pub fn remove_assessment(
        &mut self,
        node: &str,
        guideline: &str,
    ) -> Result<Assessment, Refusal> {
        self.not_proposing(crate::PROPOSING)?;
        let index = self
            .assessments
            .iter()
            .position(|each| each.node == node && each.guideline == guideline)
            .ok_or_else(|| {
                Refusal::new(
                    ASSESSMENT_UNKNOWN,
                    vec![node.to_owned(), guideline.to_owned()],
                )
            })?;
        self.revision += 1;
        Ok(self.assessments.remove(index))
    }

    /// `assessment` against the case as it is: stale when its node changed,
    /// as a mark is ([`Review::mark_state`]), or its guideline is no longer
    /// in its pass.
    pub fn assessment_state(&self, case: Case<'_>, assessment: &Assessment) -> State {
        match case.node(&assessment.node) {
            None => State::Orphaned,
            Some(node) => assessment_state_now(
                case,
                &NodeNow::of(case, node, role(case.view, node)),
                assessment,
            ),
        }
    }

    /// [`Review::assessment_state`] of each of `assessments`, in order: each
    /// node and the case's lines read once, as a review of a large case
    /// holds tens of thousands.
    pub fn assessment_states<'a>(
        &self,
        case: Case<'_>,
        assessments: impl IntoIterator<Item = &'a Assessment>,
    ) -> Vec<State> {
        let nodes: HashMap<&str, &Node> = crate::all_reviewed(case.view)
            .map(|node| (node.id.as_str(), node))
            .collect();
        let roles = roles(case.view);
        let mut read: HashMap<&str, NodeNow<'_>> = HashMap::new();
        assessments
            .into_iter()
            .map(|each| {
                let Some(node) = nodes.get(each.node.as_str()) else {
                    return State::Orphaned;
                };
                let now = read.entry(node.id.as_str()).or_insert_with(|| {
                    NodeNow::of(case, node, roles.get(node.id.as_str()).copied())
                });
                assessment_state_now(case, now, each)
            })
            .collect()
    }

    /// Each pass of `node`'s profile, in its order, with how each guideline
    /// stands (D3): `finding` where an open finding of the node cites it;
    /// otherwise its own assessment, where current; otherwise `no_finding`
    /// where a current mark of the pass says it found nothing; otherwise not
    /// assessed. `None` for a node with no profile, or none in the case.
    pub fn coverage(&self, case: Case<'_>, node: &str) -> Option<Vec<PassCoverage>> {
        let at_node = case.node(node)?;
        let now = NodeNow::of(case, at_node, role(case.view, at_node));
        coverage_now(case, &now, &Filed::of(self, |id| id == node))
    }

    /// [`Review::coverage`] of each node of the case that has a finding, a
    /// mark or an assessment, or is in `also`, and has a profile, in the
    /// case's order: what each read was given once, so a case of thousands
    /// of nodes is read once, not once a node. Each node by its SACM id,
    /// with its profile's id.
    pub fn coverages(
        &self,
        case: Case<'_>,
        also: &[String],
    ) -> Vec<(String, String, Vec<PassCoverage>)> {
        let mut named: HashSet<&str> = self
            .findings
            .iter()
            .map(|finding| finding.node.as_str())
            .chain(self.marks.iter().map(|mark| mark.node.as_str()))
            .chain(self.assessments.iter().map(|each| each.node.as_str()))
            .collect();
        named.extend(also.iter().map(String::as_str));
        if named.is_empty() {
            return Vec::new();
        }
        let by_node = self.filed_by_node();
        let none = Filed::default();
        let roles = roles(case.view);
        crate::all_reviewed(case.view)
            .filter(|node| named.contains(node.id.as_str()))
            .filter_map(|node| {
                let filed = by_node.get(node.id.as_str()).unwrap_or(&none);
                let now = NodeNow::of(case, node, roles.get(node.id.as_str()).copied());
                let passes = coverage_now(case, &now, filed)?;
                Some((node.id.clone(), now.profile?.id.clone(), passes))
            })
            .collect()
    }

    /// The guidelines of each of `nodes` still to assess in the review asked
    /// about (#1924, MF29), in the order given; a node with no profile, or
    /// none in the case, is left out. `counts` says what is of that review.
    /// A guideline is looked at by:
    ///
    /// - its own assessment or its pass's mark, while the node is as it was
    ///   judged: one judged before its statement or identifier changed is to
    ///   be judged again. The application's progress on a request keeps such
    ///   a node checked (RP2): it says what was done, this what is to do;
    /// - a finding of its pass that is open, or of the node as it is now;
    /// - a prior finding the reviewer said still applies or no longer does,
    ///   while it is open or the node is as it was filed on.
    ///
    /// A finding looks at those of its guidelines that the node's profile
    /// has, under the role it was filed under, whichever way it counts. A
    /// finding withdrawn is none. An open one that does not count, but a
    /// challenge, is itself still to judge, whatever it cites: another
    /// finding of its guideline says nothing of it.
    pub fn unassessed(
        &self,
        case: Case<'_>,
        nodes: &[String],
        counts: impl Fn(Looked<'_>) -> bool,
    ) -> Vec<(String, Unassessed)> {
        // One node is found without reading the whole case into maps.
        if let [id] = nodes {
            return case
                .node(id)
                .and_then(|node| {
                    let now = NodeNow::of(case, node, role(case.view, node));
                    let filed = Filed::of(self, |each| each == id);
                    left_of(case, &now, &filed, &counts)
                })
                .map(|left| (id.clone(), left))
                .into_iter()
                .collect();
        }
        let by_node = self.filed_by_node();
        let none = Filed::default();
        let roles = roles(case.view);
        let read: HashMap<&str, &Node> = crate::all_reviewed(case.view)
            .map(|node| (node.id.as_str(), node))
            .collect();
        nodes
            .iter()
            .filter_map(|id| {
                let node = *read.get(id.as_str())?;
                let filed = by_node.get(id.as_str()).unwrap_or(&none);
                let now = NodeNow::of(case, node, roles.get(id.as_str()).copied());
                Some((id.clone(), left_of(case, &now, filed, &counts)?))
            })
            .collect()
    }

    /// What the review holds of each node it holds anything of.
    fn filed_by_node(&self) -> HashMap<&str, Filed<'_>> {
        let mut by_node: HashMap<&str, Filed<'_>> = HashMap::new();
        for finding in &self.findings {
            by_node
                .entry(finding.node.as_str())
                .or_default()
                .findings
                .push(finding);
        }
        for mark in &self.marks {
            by_node
                .entry(mark.node.as_str())
                .or_default()
                .marks
                .push(mark);
        }
        for each in &self.assessments {
            by_node
                .entry(each.node.as_str())
                .or_default()
                .assessments
                .push(each);
        }
        by_node
    }
}

impl Mark {
    /// Whether its pass, in its node's profile now, holds one of
    /// `guidelines`: a finding citing it takes the mark away (PK7).
    pub fn is_of_any(&self, case: Case<'_>, guidelines: &HashSet<String>) -> bool {
        !guidelines.is_empty()
            && (case.node(&self.node))
                .and_then(|node| role(case.view, node))
                .and_then(|role| af_sccg::profile_of(case.catalogue, role))
                .and_then(|profile| guidelines_of(profile, self.pass.as_deref()))
                .is_some_and(|ids| ids.iter().any(|id| guidelines.contains(id)))
    }
}

/// Something filed that may have looked at a guideline: what
/// [`Review::unassessed`] asks its caller about.
#[derive(Clone, Copy)]
pub enum Looked<'a> {
    /// A finding, by when it was filed.
    Finding(&'a Finding),
    /// A prior finding, by an agent's last word on it, still applying or no
    /// longer, said at this time.
    Said(&'a Finding, f64),
    Mark(&'a Mark),
    Assessment(&'a Assessment),
}

impl Looked<'_> {
    /// Whether it was filed or said at `since` or after: of a review request
    /// asked then. An open challenge is of every request, as a guideline
    /// with one is not assessed while it is open (RP2). What was filed in
    /// the very millisecond of the request counts as after it.
    pub fn since(self, view: &af_gsn::view::View, since: f64) -> bool {
        match self {
            Self::Finding(finding) => {
                finding.filed_at >= since || finding.doubt.is_some() && finding.is_open_in(view)
            }
            Self::Said(_, at) => at >= since,
            Self::Mark(mark) => mark.at >= since,
            Self::Assessment(each) => each.at >= since,
        }
    }
}

/// What of a node is still to do in a review ([`Review::unassessed`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unassessed {
    /// The guidelines of its profile that nothing looked at.
    pub guidelines: Vec<String>,
    /// The ids of its open findings of before that nobody said still apply,
    /// or no longer do.
    pub findings: Vec<String>,
}

impl Unassessed {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.guidelines.is_empty() && self.findings.is_empty()
    }
}

/// What nothing `filed` that `counts` looked at, of the guidelines of a
/// node's profile and its open findings; `None` for a node with no profile.
fn left_of(
    case: Case<'_>,
    now: &NodeNow<'_>,
    filed: &Filed<'_>,
    counts: &impl Fn(Looked<'_>) -> bool,
) -> Option<Unassessed> {
    let profile = now.profile?;
    let mut looked: HashSet<&str> = HashSet::new();
    let mut left = Unassessed::default();
    for finding in &filed.findings {
        let open = finding.is_open_in(case.view);
        if matches!(finding.status, crate::Status::Withdrawn { .. })
            || !(open || now.is_as(&finding.filed_against))
        {
            continue;
        }
        let said = (finding.still_applies.as_ref().map(|said| said.at))
            .or_else(|| finding.no_longer_applies.as_ref().map(|said| said.at));
        if counts(Looked::Finding(finding))
            || said.is_some_and(|at| counts(Looked::Said(finding, at)))
        {
            looked.extend(judged_by(now, finding).map(String::as_str));
        } else if open && finding.doubt.is_none() {
            left.findings.push(finding.id.clone());
        }
    }
    let assessments = filed.assessments.iter().filter(|each| {
        counts(Looked::Assessment(each)) && assessment_state_now(case, now, each) == State::Current
    });
    let marks = filed.marks.iter().filter(|mark| {
        let (version, then) = (&mark.sccg_version, &mark.filed_against);
        counts(Looked::Mark(mark))
            && pass_state_now(case, now, mark.pass.as_deref(), version, then) == State::Current
    });
    looked.extend(assessments.map(|each| each.guideline.as_str()));
    looked.extend(
        marks
            .filter_map(|mark| guidelines_of(profile, mark.pass.as_deref()))
            .flatten()
            .map(String::as_str),
    );
    left.guidelines = (profile.guideline_ids.iter())
        .filter(|each| !looked.contains(each.as_str()))
        .cloned()
        .collect();
    Some(left)
}

/// The guidelines `finding` cites that it judges its node by now: those of
/// the profile, each in the pass that carries it now (PK7), for a node with
/// the role it was filed under.
fn judged_by<'a>(now: &NodeNow<'_>, finding: &'a Finding) -> impl Iterator<Item = &'a String> {
    let ids = (now.profile)
        .filter(|_| now.has_role(&finding.filed_against))
        .map_or(&[][..], |profile| &profile.guideline_ids);
    (finding.guidelines.iter()).filter(|cited| ids.contains(cited))
}

/// What a review holds of one node.
#[derive(Default)]
struct Filed<'a> {
    findings: Vec<&'a Finding>,
    marks: Vec<&'a Mark>,
    assessments: Vec<&'a Assessment>,
}

impl<'a> Filed<'a> {
    fn of(review: &'a Review, of: impl Fn(&str) -> bool) -> Self {
        Self {
            findings: review
                .findings
                .iter()
                .filter(|each| of(&each.node))
                .collect(),
            marks: review.marks.iter().filter(|each| of(&each.node)).collect(),
            assessments: review
                .assessments
                .iter()
                .filter(|each| of(&each.node))
                .collect(),
        }
    }
}

/// [`Review::coverage`] of a node read already.
fn coverage_now(case: Case<'_>, now: &NodeNow<'_>, filed: &Filed<'_>) -> Option<Vec<PassCoverage>> {
    let profile = now.profile?;
    let passes: Vec<(Option<&str>, &[String])> = if profile.review_passes.is_empty() {
        vec![(None, profile.guideline_ids.as_slice())]
    } else {
        profile
            .review_passes
            .iter()
            .map(|pass| (Some(pass.id.as_str()), pass.guideline_ids.as_slice()))
            .collect()
    };
    let open: HashSet<&str> = filed
        .findings
        .iter()
        .filter(|finding| finding.is_open_in(case.view))
        .flat_map(|finding| judged_by(now, finding))
        .map(String::as_str)
        .collect();
    let current: Vec<&Assessment> = filed
        .assessments
        .iter()
        .copied()
        .filter(|each| assessment_state_now(case, now, each) == State::Current)
        .collect();
    Some(
        passes
            .into_iter()
            .map(|(pass, ids)| {
                let mark = filed.marks.iter().copied().find(|mark| {
                    mark.pass.as_deref() == pass
                        && pass_state_now(case, now, pass, &mark.sccg_version, &mark.filed_against)
                            == State::Current
                });
                PassCoverage {
                    pass: pass.map(str::to_owned),
                    guidelines: ids
                        .iter()
                        .map(|id| Covered {
                            guideline: id.clone(),
                            assessed: stands(&open, &current, id, mark.is_some()),
                        })
                        .collect(),
                    packets: ids
                        .iter()
                        .filter_map(|id| judged_from(&open, &current, id, mark))
                        .collect(),
                }
            })
            .collect(),
    )
}

/// How guideline `id` stands among the guidelines the node's `open` findings
/// judge it by and its `current` assessments, its pass `marked` or not.
fn stands(
    open: &HashSet<&str>,
    current: &[&Assessment],
    id: &str,
    marked: bool,
) -> Option<Assessed> {
    if open.contains(id) {
        return Some(Assessed::Finding);
    }
    if let Some(own) = current.iter().find(|each| each.guideline == id) {
        return Some(own.code.into());
    }
    marked.then_some(Assessed::NoFinding)
}

/// The packet guideline `id` was judged from, if one is recorded, by the
/// same filing [`stands`] takes its assessment from.
fn judged_from(
    open: &HashSet<&str>,
    current: &[&Assessment],
    id: &str,
    mark: Option<&Mark>,
) -> Option<u32> {
    if open.contains(id) {
        return None;
    }
    match current.iter().find(|each| each.guideline == id) {
        Some(own) => own.packet,
        None => mark?.packet,
    }
}

/// [`Review::assessment_state`] of a node read already.
fn assessment_state_now(case: Case<'_>, now: &NodeNow<'_>, assessment: &Assessment) -> State {
    let pass = assessment.pass.as_deref();
    let state = pass_state_now(
        case,
        now,
        pass,
        &assessment.sccg_version,
        &assessment.filed_against,
    );
    if state != State::Current {
        return state;
    }
    let in_pass = now
        .profile
        .and_then(|profile| guidelines_of(profile, pass))
        .is_some_and(|ids| ids.contains(&assessment.guideline));
    if in_pass {
        State::Current
    } else {
        State::Stale(vec![crate::Change::Pass])
    }
}

/// The guidelines of `pass` of `profile`, or of the profile where it has no
/// passes and `pass` is `None`.
fn guidelines_of<'a>(
    profile: &'a af_sccg::catalogue::Profile,
    pass: Option<&str>,
) -> Option<&'a [String]> {
    match pass {
        None if profile.review_passes.is_empty() => Some(&profile.guideline_ids),
        None => None,
        Some(id) => profile
            .review_passes
            .iter()
            .find(|each| each.id == id)
            .map(|each| each.guideline_ids.as_slice()),
    }
}
