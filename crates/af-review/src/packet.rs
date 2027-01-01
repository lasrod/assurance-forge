//! A node's review packet (milestone 4, step 3; "Review packets" in `ARCHITECTURE.md`).
//!
//! What SCCG says a reviewer of one element is given (PK1): its profile and
//! passes, each guideline whole, every data package the profile names under
//! the catalogue's own field names, in the state SCCG's availability rule
//! gives it (PK2, PK3), and the node's pre-check results (PK4). It is built
//! the same way every time from the case, the glossary, the review and the
//! catalogue, and holds no time and no sentence of the application's own.
//!
//! A package the case has no carrier for is `not_implemented` with a code,
//! never `empty`. `PARENT` and `STRATEGY` list every parent and strategy,
//! and `INHERITED_CONTEXT` walks every path up (contract 4.0.0, PK5).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use af_gsn::challenges::{Standing, challenges};
use af_gsn::metamodel::in_gsn_direction;
use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, StatedType, View, stated_type};
use af_gsn::wellformed::support_by_contracts;
use af_sccg::catalogue::{AvailabilityState, Code, DataPackage, Guideline, Profile, WhenAbsent};
use af_sccg::catalogue::{CHOICE, CONTRACT_REFERENCE, MODULE_REFERENCE, OTHER, UNKNOWN};
use af_sccg::prechecks::{Candidate, cited, prechecks};
use af_sccg::{Catalogue, Role, role};
use af_terms::{Glossary, Matcher};
use sacm::model::{AssertionDeclaration, ElementKind as SacmKind, SacmElement};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::{Case, Refusal, Review, Status};

/// Not implemented: the case has no carrier for the package (PK2).
pub const NO_CARRIER: &str = "AF-REVIEW-020";
/// No packet: the node has no profile (V14).
pub const NO_PACKET: &str = "AF-REVIEW-021";
/// The package of the user's intent, which no profile of 0.12.0 names.
const INTENT: &str = "USER_REVIEW_INTENT";
/// The package of the glossary's terms the packet's texts use.
const GLOSSARY: &str = "PROJECT_GLOSSARY";
/// The package of a node's prior findings. Every profile of SCCG 0.12.0
/// names it (#1040), as a packet needs it: a node's open prior findings are
/// what an agent cites or says no longer apply, and a pass with one open is
/// not marked nothing found (AF-REVIEW-022).
pub(crate) const HISTORY: &str = "CHANGE_HISTORY";
/// The other claims under the selected claim's strategies (contract 5.1.0).
/// They only say which claim covers which case.
const SIBLINGS: &str = "SIBLING_CLAIMS";
/// The challenges of the node, and of the relationships it is an end of
/// (contract 6.2.0).
const CHALLENGES: &str = "CHALLENGES";
/// The `relationship_type` of a parent that is only an end of a relationship
/// the node challenges.
const CHALLENGED_END: &str = "ChallengedRelationshipEnd";
/// The field of a supported claim that names its other direct evidence.
pub(crate) const OTHER_EVIDENCE: &str = "other_evidence_ids";
/// Filed from a packet: the finding's node is not the packet's (PK9).
pub const NOT_THE_PACKETS_NODE: &str = "AF-REVIEW-024";
/// Filed from a packet: a guideline is not in the pass named (PK9).
pub const NOT_IN_THE_PASS: &str = "AF-REVIEW-025";
/// Filed from a packet: the packet is of another SCCG version (PK9).
pub const ANOTHER_VERSION: &str = "AF-REVIEW-026";

/// A node's review packet (PK1). Its JSON is snake_case, as SCCG's names are.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Packet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub sccg_version: String,
    pub schema_version: String,
    pub element: Selected,
    pub profile: PacketProfile,
    /// The catalogue's rule for a package that is not available, verbatim.
    pub when_unavailable: String,
    /// The catalogue's rule for a package cut at its `max_items`, verbatim.
    pub when_partial: String,
    /// What each state of a package means, verbatim.
    pub availability_states: Vec<AvailabilityState>,
    /// How the passes' findings are merged, verbatim.
    pub review_pass_merge: String,
    /// What the reviewer returns, as SCCG's `review_result` says (G5).
    pub review_result: PacketReviewResult,
    pub passes: Vec<PacketPass>,
    /// Each guideline of the profile, whole, in the profile's order.
    pub guidelines: Vec<Guideline>,
    pub data_packages: Vec<PacketPackage>,
    pub prechecks: Vec<PrecheckResult>,
}

/// The node reviewed.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Selected {
    /// Its SACM id.
    pub element_id: String,
    /// Its GSN identifier as the whole case shows it: `[Module]G1` where
    /// a node of another module has the same identifier (MX22), as an
    /// agent's tree and element name it.
    pub identifier: String,
    pub element_role: String,
    /// The `element_types` name of its role.
    pub element_type: String,
    /// For a confidence claim drawn as a node, each assurance claim point
    /// that shows it (E11): the asserted relationship whose `metaClaim`
    /// names the claim, GSN v3 §1:5's "assertion" the claim is about.
    /// Absent for any other node. SCCG 0.12.0 sends the same as the package
    /// `CONFIDENCE_OF` (V33); this stays beside it until #1397's L2.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub acp_of: Vec<AcpOf>,
    /// GSN's defeated decorator is on it (GSN v3 §1:6.2.4; challenges plan
    /// DF3, DF7): a challenge of it succeeded, or, for an away element, of
    /// the element it repeats. It is still reviewed (DF10), and the
    /// reviewer is told, as the diagram shows it. SCCG names no field for
    /// it, so it is sent here, beside the node, as `acp_of` is. Absent when
    /// it is not defeated. A defeated line to a parent is marked on that
    /// parent in `PARENT` (`line_defeated`, V21).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub defeated: bool,
    /// Each open finding of the node that the session itself filed while the
    /// node had another role: its `finding_id`, and `element_role` as it
    /// was. It does not judge its guideline of the node as it is now.
    /// `CHANGE_HISTORY` leaves the session's own findings out (MF17), so
    /// nothing in it says so; of any other, its `element_type` there does
    /// (PK11).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub findings_of_another_role: Vec<Value>,
}

/// An assurance claim point that shows the packet's node (V33): the
/// relationship it is on, as the diagram draws it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AcpOf {
    /// The relationship's SACM id.
    pub relationship: String,
    /// `SupportedBy` or `InContextOf`, as `PARENT` names a relationship.
    pub relationship_type: String,
    /// The ends of the line the ACP is drawn on, the relationship's first
    /// (E11), in GSN's direction: `from` is the node the line leaves (the
    /// goal supported, or put in context), `to` the node it reaches; for an
    /// inference through a Strategy, the Strategy (GSN v3 §1:5.3.3). Each
    /// as an element in a package's list is: `element_id`, `element_type`,
    /// `text`.
    pub from: Value,
    pub to: Value,
}

/// SCCG's `review_result` as a packet sends it (G5 of the SCCG 0.12 plan):
/// its instruction, verbatim, followed by the assessment codes with their
/// meanings, as SCCG's tool integration says every review request carries
/// them, split into passes or not. The pass and review states are the
/// tool's, not the reviewer's, and are not sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PacketReviewResult {
    pub instruction: String,
    pub assessment_codes: Vec<Code>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PacketProfile {
    pub data_rationale: af_sccg::catalogue::DataRationale,
    pub id: String,
    pub display_name: String,
}

/// A pass of the review. A profile without passes is one, with no id, no
/// question and no instruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PacketPass {
    pub id: Option<String>,
    pub display_name: Option<String>,
    pub question: Option<String>,
    /// `review_pass_instruction` with the question in it.
    pub instruction: Option<String>,
    pub guideline_ids: Vec<String>,
}

/// The state of a package (PK3), as the catalogue names it: `partial` when
/// a list of it was cut at the catalogue's `max_items` for it, or the
/// glossary holds terms too long to be looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Withheld,
    Available,
    Partial,
    Empty,
    NotImplemented,
}

/// Why a package is not implemented: a code and what it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Reason {
    pub code: &'static str,
    pub arguments: Vec<String>,
}

/// A data package of the packet (PK2).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PacketPackage {
    pub id: String,
    pub required: bool,
    pub state: Availability,
    /// Its fields, under the catalogue's names; `None` when not implemented.
    pub data: Option<Map<String, Value>>,
    /// Why it is not implemented.
    pub reason: Option<Reason>,
    /// For a `partial` package, how many items each list cut at its
    /// `max_items` left out, by the field's name, and for the glossary how
    /// many of its terms were not looked for in the texts, used there or not
    /// ([`af_terms::TERM_LOOKED_FOR_MAX`]); none for any other.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub omitted: BTreeMap<String, usize>,
    /// The profile's exception for it when it is not available.
    pub when_absent: Option<WhenAbsent>,
}

/// What a pre-check gave for the node (PK4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PrecheckOutcome {
    Candidate,
    Clear,
    NotRun,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PrecheckResult {
    pub precheck_id: String,
    pub display_name: String,
    pub related_guideline_ids: Vec<String>,
    pub result_type: String,
    /// The catalogue's interpretation, verbatim.
    pub interpretation: String,
    pub result: PrecheckOutcome,
    /// For a `missing_fields` check that fired, the fields it names.
    pub missing_fields: Vec<String>,
}

/// What a packet is built from, beside the case: the glossary in the
/// packet's language, and the review.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub glossary: &'a Glossary,
    pub review: &'a Review,
    /// The ids of the findings filed in the review the packet is read for:
    /// not an earlier review's, so not `prior_findings` (V29). For an
    /// agent, what its session filed in the review it is doing (MF17); none
    /// for a person's packet.
    pub current: &'a BTreeSet<String>,
}

/// The profile whose packets are the largest, and the packages it says why
/// it sends: what a reviewer must know to use them. A sibling's case is no
/// gap in the claim, and a claim is judged against its own assignment (SCCG
/// #108); a doubt already raised is not raised again, and support that is
/// unfinished on purpose is not complete (SCCG #126). The rest say which guideline needs which package, which the
/// guidelines given already do.
const SAID_FOR_CLAIMS: (&str, [&str; 4]) = (
    "claim_review",
    [SIBLINGS, "PARENT", CHALLENGES, "EVIDENCE_PATH"],
);

/// The catalogue's words on why `profile` sends each package, verbatim: all
/// of them, but for a claim [`SAID_FOR_CLAIMS`] alone (#1788).
fn rationales(profile: &af_sccg::catalogue::Profile) -> af_sccg::catalogue::DataRationale {
    let mut said = profile.data_rationale.clone();
    let (claims, packages) = SAID_FOR_CLAIMS;
    if profile.id == claims {
        for each in [&mut said.required, &mut said.optional] {
            each.retain(|rationale| packages.contains(&rationale.id.as_str()));
        }
    }
    said
}

/// The packet of `node` in `case` (PK1), with the user's `intent`, if any.
/// `case.view` is the whole case's view in the packet's language: its texts
/// are the packet's.
///
/// # Errors
///
/// `AF-REVIEW-001` for a node the case does not have, `AF-REVIEW-021` for
/// one with no profile.
pub fn packet(
    case: Case<'_>,
    sources: Sources<'_>,
    node: &str,
    intent: Option<&str>,
) -> Result<Packet, Refusal> {
    let at = case.node(node).ok_or_else(|| case.not_a_node(node))?;
    let (node_role, profile) = role(case.view, at)
        .and_then(|found| Some((found, af_sccg::profile_of(case.catalogue, found)?)))
        .ok_or_else(|| {
            // An away element is reviewed where it belongs (V14): the
            // element it repeats follows, for the reviewer to go to.
            let mut arguments = vec![node.to_owned()];
            arguments.extend(at.away.as_ref().map(|away| away.cites.clone()));
            Refusal::new(NO_PACKET, arguments)
        })?;
    let catalogue = case.catalogue;
    let builder = Builder {
        case,
        sources,
        node: at,
        role: node_role,
        intent,
        support: OnceCell::new(),
        disputes: OnceCell::new(),
        originals: OnceCell::new(),
    };
    let acp_of = builder.acp_of();
    let built = builder.packages(profile, &acp_of);
    let candidates = prechecks(case.document, case.view, catalogue);
    let prechecks = precheck_results(catalogue, profile, &built, &candidates, at);
    let mut packet = Packet {
        status: None,
        reason: None,
        sccg_version: catalogue.sccg_version.clone(),
        schema_version: catalogue.schema_version.clone(),
        element: Selected {
            element_id: at.id.clone(),
            identifier: at.shown_identifier(),
            element_role: node_role.as_str().to_owned(),
            element_type: builder.reviewed_type(),
            acp_of,
            defeated: at.defeated,
            findings_of_another_role: builder.findings_of_another_role(),
        },
        profile: PacketProfile {
            data_rationale: rationales(profile),
            id: profile.id.clone(),
            display_name: profile.display_name.clone(),
        },
        when_unavailable: catalogue.when_unavailable.clone(),
        when_partial: catalogue.when_partial.clone(),
        availability_states: catalogue.availability_states.clone(),
        review_pass_merge: catalogue.review_pass_merge.clone(),
        review_result: PacketReviewResult {
            instruction: catalogue.review_result.instruction.clone(),
            assessment_codes: catalogue.review_result.assessment_codes.clone(),
        },
        passes: passes(profile, catalogue.review_pass_instruction.as_deref()),
        guidelines: profile
            .guideline_ids
            .iter()
            .filter_map(|id| catalogue.guideline(id).cloned())
            .collect(),
        data_packages: built,
        prechecks,
    };
    packet.check_selected(catalogue);
    Ok(packet)
}

impl Packet {
    /// A missing selected element gives the caller a result with no work
    /// for a reviewer, even for a profile with one unnamed pass.
    pub fn check_selected(&mut self, catalogue: &Catalogue) {
        if let Some(selected) = self.data_packages.iter().find(|p| {
            p.state != Availability::Available
                && catalogue
                    .data_package(&p.id)
                    .is_some_and(|d| d.role == "selected_element")
        }) {
            self.status = Some("not_performed");
            self.reason = Some(format!(
                "{} ({})",
                selected.id,
                json!(selected.state).as_str().unwrap_or_default()
            ));
            self.passes.clear();
            self.guidelines.clear();
            self.prechecks.clear();
        }
    }

    /// The packet for one pass's reviewer (#807): only the pass `pass`, with
    /// its instruction, only its guidelines, in the profile's order, and only
    /// the pre-checks related to one of them. The rest is the packet's, so a finding filed from it cites the same
    /// packet and is checked against the whole one (PK9).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-027`, with the pass and the profile, for a pass the
    /// profile does not have; a profile without passes has none to name.
    pub fn of_pass(mut self, pass: &str) -> Result<Packet, Refusal> {
        self.passes.retain(|each| each.id.as_deref() == Some(pass));
        let Some(kept) = self.passes.first() else {
            return Err(Refusal::new(
                crate::PASS_UNKNOWN,
                vec![pass.to_owned(), self.profile.id.clone()],
            ));
        };
        let ids = kept.guideline_ids.clone();
        self.guidelines
            .retain(|guideline| ids.contains(&guideline.id));
        // A pre-check points to guidelines; one of another pass only points
        // to what this reviewer neither reads nor may cite (PK9).
        self.prechecks.retain(|precheck| {
            precheck
                .related_guideline_ids
                .iter()
                .any(|id| ids.contains(id))
        });
        Ok(self)
    }
}

/// Checks a finding filed from `packet` against it (PK9, RA4): its node is
/// the packet's, the packet is of the catalogue's version, and each
/// guideline is in the pass named (the one pass, for a profile without).
///
/// # Errors
///
/// `AF-REVIEW-024`, `AF-REVIEW-026` or `AF-REVIEW-025`, in that order.
pub fn check_from_packet(
    case: Case<'_>,
    packet: &Packet,
    node: &str,
    pass: Option<&str>,
    guidelines: &[String],
) -> Result<(), Refusal> {
    if packet.element.element_id != node {
        return Err(Refusal::new(
            NOT_THE_PACKETS_NODE,
            vec![node.to_owned(), packet.element.element_id.clone()],
        ));
    }
    if packet.sccg_version != case.catalogue.sccg_version {
        return Err(Refusal::new(
            ANOTHER_VERSION,
            vec![
                packet.sccg_version.clone(),
                case.catalogue.sccg_version.clone(),
            ],
        ));
    }
    let named = packet.passes.iter().find(|each| each.id.as_deref() == pass);
    for id in guidelines {
        if !named.is_some_and(|each| each.guideline_ids.contains(id)) {
            let mut arguments = vec![id.clone()];
            arguments.extend(pass.map(str::to_owned));
            return Err(Refusal::new(NOT_IN_THE_PASS, arguments));
        }
    }
    Ok(())
}

/// The passes of `profile`, each instruction with its question in it.
fn passes(profile: &Profile, instruction: Option<&str>) -> Vec<PacketPass> {
    if profile.review_passes.is_empty() {
        return vec![PacketPass {
            id: None,
            display_name: None,
            question: None,
            instruction: None,
            guideline_ids: profile.guideline_ids.clone(),
        }];
    }
    profile
        .review_passes
        .iter()
        .map(|pass| PacketPass {
            id: Some(pass.id.clone()),
            display_name: Some(pass.display_name.clone()),
            question: Some(pass.question.clone()),
            instruction: instruction.map(|text| text.replace("{question}", &pass.question)),
            guideline_ids: pass.guideline_ids.clone(),
        })
        .collect()
}

/// SCCG's `element_types` name for an ACP's description: of the
/// justification role, as `GSN Justification` is, so not found by the role.
const CONFIDENCE_ARGUMENT: &str = "GSN Confidence Argument";

/// The `element_types` name of `role` in GSN.
fn element_type(case: Case<'_>, role: Role) -> Option<String> {
    case.catalogue
        .element_types
        .iter()
        .find(|element| element.is_gsn(role))
        .map(|element| element.element.clone())
}

/// The type of `node` as a package's list names it, always a string
/// (contract 4.0.0's `element`): the `element_types` name of its role;
/// for a node with none, of the kind it is drawn as (a goal a challenge line
/// leaves a counter claim), which for an away element whose element the
/// case does not hold is that element's (MX3); a module or contract
/// reference, and a choice, by its GSN name (contract 6.0.0); a node
/// drawn neutral by what the file states it is (V40): `Unknown` for nothing,
/// `Other` for a type SCCG has no name for, which is the second value, the
/// element's `source_type`.
fn gsn_type(case: Case<'_>, node: &Node) -> (String, Option<String>) {
    if let Some(found) = role(case.view, node).and_then(|found| element_type(case, found)) {
        return (found, None);
    }
    let drawn = match node.kind {
        // A goal a challenge line leaves is a counter claim, as `role`
        // reads one.
        NodeKind::Goal
            if case
                .view
                .edges
                .iter()
                .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == node.id) =>
        {
            Role::Challenge
        }
        NodeKind::Goal => Role::Claim,
        NodeKind::Strategy => Role::Strategy,
        NodeKind::Solution => Role::Evidence,
        NodeKind::Context => Role::Context,
        NodeKind::Assumption => Role::Assumption,
        NodeKind::Justification => Role::Justification,
        NodeKind::ModuleReference => return (MODULE_REFERENCE.to_owned(), None),
        NodeKind::ContractReference => return (CONTRACT_REFERENCE.to_owned(), None),
        NodeKind::Choice => return (CHOICE.to_owned(), None),
        NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => {
            return match stated_type(case.document, &node.id) {
                Some(StatedType::Context) => {
                    let name = element_type(case, Role::Context);
                    (name.unwrap_or_else(|| UNKNOWN.to_owned()), None)
                }
                Some(StatedType::Choice) => (CHOICE.to_owned(), None),
                Some(StatedType::Other(stated)) => (OTHER.to_owned(), Some(stated)),
                None => (UNKNOWN.to_owned(), None),
            };
        }
    };
    (
        element_type(case, drawn).unwrap_or_else(|| UNKNOWN.to_owned()),
        None,
    )
}

/// What a package's builder gives: its fields, or why it has none.
enum Built {
    Fields(Map<String, Value>),
    /// Its fields, and how many more items of the one named there are that
    /// the view could not place.
    Short(Map<String, Value>, &'static str, usize),
    Not(Reason),
}

struct Builder<'a> {
    case: Case<'a>,
    sources: Sources<'a>,
    node: &'a Node,
    role: Role,
    intent: Option<&'a str>,
    /// [`Builder::support`], which two parts of a packet read.
    support: OnceCell<Support<'a>>,
    /// [`Builder::disputes`], which `PARENT` and `CHALLENGES` read.
    disputes: OnceCell<Disputes<'a>>,
    /// [`Builder::original`], by away element.
    originals: OnceCell<HashMap<&'a str, (&'a str, bool)>>,
}

/// The challenges of the case.
struct Disputes<'a> {
    /// Each challenge line, and whether it is defeated, or its challenger.
    challenges: Vec<(&'a Edge, bool)>,
    /// Where an undefeated challenge stands, by what it is of, and, for one
    /// of the line by which a challenger challenges a relationship, by that
    /// challenger ([`Disputes::resolution`]).
    undefeated: HashMap<(&'a str, Option<&'a str>), Option<&'static str>>,
    lines: ChallengedLines<'a>,
    /// Each node's place in the argument, by its id.
    place: HashMap<&'a str, usize>,
    /// The nodes that challenge something the view does not place, or a
    /// relationship it does not draw whole, or that support or qualify what
    /// it does not place: what these are attached to is then not all known.
    astray: HashSet<String>,
}

/// The undefeated challenges of one thing: whether they are one, by one
/// relationship or by one challenger. Of no size, however many they are.
#[derive(Clone, Default)]
struct Sole {
    by: Option<(String, String)>,
    relationships: bool,
    challengers: bool,
}

impl Sole {
    fn add(&mut self, relationship: &str, challenger: &str) {
        match &self.by {
            None => self.by = Some((relationship.to_owned(), challenger.to_owned())),
            Some((one, from)) => {
                self.relationships |= one != relationship;
                self.challengers |= from != challenger;
            }
        }
    }

    fn merge(&mut self, other: &Self) {
        if let Some((relationship, challenger)) = &other.by {
            self.add(relationship, challenger);
            self.relationships |= other.relationships;
            self.challengers |= other.challengers;
        }
    }

    fn is_one(&self) -> bool {
        self.by.is_some() && !(self.relationships && self.challengers)
    }
}

/// The resolution of one challenge the case holds more than once: what every
/// one of them says, and nothing where they do not agree.
#[derive(Clone, Copy, Default)]
struct Said(Option<Option<&'static str>>);

impl Said {
    fn add(&mut self, resolution: Option<&'static str>) {
        self.0 = Some(match self.0 {
            Some(had) if had != resolution => None,
            _ => resolution,
        });
    }

    fn agreed(self) -> Option<&'static str> {
        self.0.flatten()
    }
}

/// Whether any of one challenger's challenges of one thing is defeated, and
/// whether any is not.
#[derive(Clone, Copy, Default)]
struct Defeats {
    some: bool,
    others: bool,
}

impl Defeats {
    fn add(&mut self, defeated: bool) {
        self.some |= defeated;
        self.others |= !defeated;
    }

    fn all(self) -> bool {
        self.some && !self.others
    }
}

/// [`Disputes::order`]: one for each kind of line between two nodes.
type Order<'e> = (usize, usize, &'e str, &'static str);

impl Disputes<'_> {
    /// Where the relationship `line` draws is listed: by its ends' places.
    /// Two of one kind that join the same ends are one (SCCG 0.20.0).
    fn order<'e>(&self, line: &'e Edge) -> Order<'e> {
        let place = |id: &str| self.place.get(id).copied().unwrap_or(usize::MAX);
        let ends = (place(&line.from), place(&line.to));
        let kind = kind_word(line.kind);
        (ends.0, ends.1, &line.to, kind)
    }

    /// Where one challenger's challenge of `of` stands as SCCG says it
    /// (`resolution`), where that can be told; of the line `line` of it.
    fn resolution(&self, of: &str, line: Option<&Edge>, had: Defeats) -> Option<&'static str> {
        let challenger = line.filter(|line| line.to_relationship);
        match (had.some, had.others) {
            (true, false) => Some("answered"),
            // Records of one challenge that do not agree.
            (true, true) => None,
            _ => *(self.undefeated).get(&(of, challenger.map(|line| line.from.as_str())))?,
        }
    }
}

/// A relationship as SCCG names one: the kind of its line and its two ends,
/// from the node it leaves. A relationship of SACM that joins several nodes
/// is given as each line of it. A line at a relationship is never given: a
/// challenge of it is one of the node it leaves.
fn relationship(line: &Edge) -> Value {
    json!({
        "relationship_type": kind_word(line.kind),
        "from_id": line.from,
        "to_id": line.to,
    })
}

/// The support of the case, and what each node cites that is not here.
type Support<'a> = (Routes<'a>, Vec<Option<String>>);

impl<'a> Builder<'a> {
    fn packages(&self, profile: &Profile, acp_of: &[AcpOf]) -> Vec<PacketPackage> {
        let mut out: Vec<PacketPackage> = Vec::new();
        let ids = profile
            .required_data
            .iter()
            .map(|id| (id, true))
            .chain(profile.optional_data.iter().map(|id| (id, false)));
        // The glossary and the history are of every element the packet
        // names, so they are built after the others.
        let mut later: Vec<(&str, bool)> = Vec::new();
        for (id, required) in ids {
            if id == GLOSSARY || id == HISTORY {
                later.push((id, required));
                out.push(placeholder(id, required));
                continue;
            }
            let built = self.build(id);
            out.push(self.package(profile, id, required, built));
        }
        let (siblings, others): (Vec<PacketPackage>, Vec<PacketPackage>) =
            (out.iter().cloned()).partition(|each| each.id == SIBLINGS || each.id == CHALLENGES);
        let mut named = named_elements(&self.node.id, &others);
        // The ends of the lines whose ACPs the packet names are its
        // elements too (V33): their terms and findings with the rest.
        for acp in acp_of {
            for end in [&acp.from, &acp.to] {
                if let Some(id) = end["element_id"].as_str()
                    && !named.iter().any(|named| named == id)
                {
                    named.push(id.to_owned());
                }
            }
        }
        // A sibling, or a challenger, is not under review: its terms are
        // looked up, as its text is in the packet, and its findings are not
        // sent.
        let reviewed = named.clone();
        for id in named_elements(&self.node.id, &siblings) {
            if !named.contains(&id) {
                named.push(id);
            }
        }
        for (id, required) in later {
            let built = if id == GLOSSARY {
                self.glossary(&named)
            } else {
                self.history(&reviewed)
            };
            let package = self.package(profile, id, required, built);
            if let Some(slot) = out.iter_mut().find(|each| each.id == *id) {
                *slot = package;
            }
        }
        // No profile names the user's intent; the catalogue publishes it,
        // so an intent given is sent under it, after the profile's.
        let intent = self.intent.map(str::trim).filter(|text| !text.is_empty());
        if intent.is_some()
            && !out.iter().any(|each| each.id == INTENT)
            && self.case.catalogue.data_package(INTENT).is_some()
        {
            let built = self.build(INTENT);
            out.push(self.package(profile, INTENT, false, built));
        }
        out
    }

    /// The package `id` in its state (PK3): available when every required
    /// field is there and one field is populated, empty when none is;
    /// partial when a list was cut at its `max_items`, its first items kept
    /// in the field's order and the count left out in `omitted`. The glossary
    /// is partial too, even with no term in it, when it holds terms that were
    /// not looked for: it does not say that the texts use none.
    fn package(&self, profile: &Profile, id: &str, required: bool, built: Built) -> PacketPackage {
        let definition = self.case.catalogue.data_package(id);
        let mut omitted: BTreeMap<String, usize> = BTreeMap::new();
        let mut not_placed = None;
        let built = match built {
            Built::Short(fields, field, count) => {
                not_placed = Some((field, count));
                Built::Fields(fields)
            }
            other => other,
        };
        let (state, data, reason) = match built {
            Built::Short(..) => unreachable!("made fields above"),
            Built::Not(reason) => (Availability::NotImplemented, None, Some(reason)),
            Built::Fields(mut fields) => {
                let missing: Vec<String> = definition
                    .map(|definition| {
                        definition
                            .required_fields
                            .iter()
                            .filter(|field| !fields.contains_key(field.as_str()))
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
                if missing.is_empty() {
                    // Each list cut at the catalogue's most for it, its first
                    // items kept in the field's own order (SCCG 0.12.0).
                    for (field, most) in definition.iter().flat_map(|found| &found.max_items) {
                        if let Some(Value::Array(items)) = fields.get_mut(field) {
                            let most = *most as usize;
                            if items.len() > most {
                                omitted.insert(field.clone(), items.len() - most);
                                items.truncate(most);
                            }
                        }
                    }
                    if let Some((field, count)) = not_placed.filter(|(_, count)| *count > 0) {
                        *omitted.entry(field.to_owned()).or_default() += count;
                    }
                    // Counted only for the claims that are sent.
                    let cut = self.cut_other_evidence(&mut fields);
                    if cut > 0 {
                        omitted.insert(OTHER_EVIDENCE.to_owned(), cut);
                    }
                    let unsought = if id == GLOSSARY {
                        self.sources.glossary.not_looked_for().count()
                    } else {
                        0
                    };
                    if unsought > 0 {
                        *omitted.entry("terms".to_owned()).or_default() += unsought;
                    }
                    let state = if !omitted.is_empty() {
                        Availability::Partial
                    } else if fields.values().any(populated) {
                        Availability::Available
                    } else {
                        Availability::Empty
                    };
                    (state, Some(fields), None)
                } else {
                    let mut arguments = vec![id.to_owned()];
                    arguments.extend(missing);
                    (
                        Availability::NotImplemented,
                        None,
                        Some(Reason {
                            code: NO_CARRIER,
                            arguments,
                        }),
                    )
                }
            }
        };
        let when_absent = matches!(state, Availability::Empty | Availability::NotImplemented)
            .then(|| {
                profile
                    .when_absent
                    .iter()
                    .find(|absent| absent.id == id)
                    .cloned()
            })
            .flatten();
        PacketPackage {
            id: id.to_owned(),
            required,
            state,
            data,
            reason,
            omitted,
            when_absent,
        }
    }

    fn build(&self, id: &str) -> Built {
        let definition = self.case.catalogue.data_package(id);
        if definition.is_some_and(|package| package.role == "selected_element") {
            return self.selected(definition);
        }
        match id {
            SIBLINGS => self.sibling_claims(),
            CHALLENGES => self.challenges(),
            "PARENT" => self.parent(),
            "CHILDREN" => self.children(),
            "DIRECT_CONTEXT" => self.direct_context(),
            "INHERITED_CONTEXT" => self.inherited_context(),
            "STRATEGY" => self.strategy(),
            "CONFIDENCE_OF" => self.confidence_of(),
            "EVIDENCE_ITEM" => self.evidence_item(),
            "EVIDENCE_PATH" => self.evidence_path(),
            "SUPPORTED_CLAIMS" => self.supported_claims(),
            INTENT => fields([(
                "review_intent",
                json!(self.intent.map(str::trim).unwrap_or_default()),
            )]),
            // EVIDENCE_BASIS, STANDARD_LINKS, and any package a later
            // catalogue adds: no carrier.
            _ => no_carrier(id),
        }
    }

    fn node(&self, id: &str) -> Option<&'a Node> {
        self.case.node(id)
    }

    /// The node, with nothing beside it, and each away element that repeats
    /// it, with its place in the argument.
    fn repeats(&self) -> HashMap<&'a str, Option<usize>> {
        let id = self.node.id.as_str();
        let nodes = self.case.view.nodes.iter().enumerate();
        nodes
            .filter(|(_, node)| self.original(&node.id).is_some_and(|(of, _)| of == id))
            .map(|(place, node)| (node.id.as_str(), Some(place)))
            .chain([(id, None)])
            .collect()
    }

    /// The element the away element `id` repeats, and whether it is evidence;
    /// none for any other, and for one whose element is not in the view. An
    /// away element of an away element is not drawn as one (AF-VIEW-019).
    fn original(&self, id: &str) -> Option<(&'a str, bool)> {
        let all = self.originals.get_or_init(|| {
            let nodes = &self.case.view.nodes;
            let kinds: HashMap<&str, NodeKind> = (nodes.iter().rev())
                .map(|node| (node.id.as_str(), node.kind))
                .collect();
            (nodes.iter())
                .filter_map(|node| {
                    let cites = node.away.as_ref()?.cites.as_str();
                    let kind = kinds.get(cites)?;
                    Some((node.id.as_str(), (cites, *kind == NodeKind::Solution)))
                })
                .collect()
        });
        all.get(id).copied()
    }

    /// What `edge` attaches to a parent, each with that parent and the
    /// relationship: the node it puts under it ([`hangs`]), and, as an away
    /// element has no packet, the element that one repeats, for a challenge,
    /// and for evidence its support too (SCCG 0.20.0). An away goal's own
    /// support is a use of the goal, not what the goal is under.
    fn attaches<'e>(
        &'e self,
        edge: &'e Edge,
    ) -> impl Iterator<Item = (&'e str, &'e str, &'static str)> {
        hangs(edge).into_iter().flat_map(|(node, parent, kind)| {
            let of = self
                .original(node)
                .filter(|(_, evidence)| kind == "Challenges" || kind == "SupportedBy" && *evidence);
            std::iter::once(node)
                .chain(of.map(|(original, _)| original))
                .map(move |node| (node, parent, kind))
        })
    }

    /// For a challenge of a relationship, [`scopes`] of it, for the element
    /// an away challenger repeats too.
    fn scopes<'e>(
        &'e self,
        lines: &'e ChallengedLines<'_>,
        edge: &'e Edge,
    ) -> impl Iterator<Item = (&'e str, &'e str)> {
        scopes(lines, edge).flat_map(|(challenger, from)| {
            std::iter::once(challenger)
                .chain(self.original(challenger).map(|(original, _)| original))
                .map(move |challenger| (challenger, from))
        })
    }

    /// The nodes `node` hangs from ([`Self::attaches`]), each once, with the
    /// first of `Challenges`, `SupportedBy` and `InContextOf` that ties it
    /// to that parent. Not the ends of a relationship it challenges.
    fn parents(&self, node: &str) -> Vec<(String, &'static str)> {
        let rank = |kind: &str| match kind {
            "Challenges" => 0,
            "SupportedBy" => 1,
            _ => 2,
        };
        let mut found: Vec<(String, &'static str)> = Vec::new();
        let mut index: HashMap<&str, usize> = HashMap::new();
        for edge in &self.case.view.edges {
            for (_, parent, kind) in self.attaches(edge).filter(|(below, ..)| *below == node) {
                let at = *index.entry(parent).or_insert(found.len());
                match found.get_mut(at) {
                    Some((_, had)) if rank(kind) < rank(had) => *had = kind,
                    Some(_) => {}
                    None => found.push((parent.to_owned(), kind)),
                }
            }
        }
        found
    }

    /// Whether the lines that put `node` under `parent`, those of `kinds`,
    /// are defeated (DF4).
    fn lines_to_parent(&self, node: &str, parent: &str, kinds: impl Fn(&str) -> bool) -> Defeats {
        let mut had = Defeats::default();
        for edge in &self.case.view.edges {
            if (self.attaches(edge))
                .any(|(below, above, kind)| below == node && above == parent && kinds(kind))
            {
                had.add(edge.defeated);
            }
        }
        had
    }

    /// The case's challenges, each with where it stands.
    fn disputes(&self) -> &Disputes<'a> {
        self.disputes.get_or_init(|| self.read_disputes())
    }

    /// Where a challenge stands, by SCCG's rule: `answered` when it is
    /// defeated itself; `sustained` when what it is of is defeated, and by
    /// this one, as no other undefeated challenge of it is known; `open`
    /// when neither is, whatever replies to it, as an undecided reply
    /// answers nothing. One of several challenges of what is defeated has
    /// none: the case does not say by which.
    fn read_disputes(&self) -> Disputes<'a> {
        let view = self.case.view;
        let mut place: HashMap<&str, usize> = HashMap::new();
        for (at, node) in view.nodes.iter().enumerate() {
            place.entry(node.id.as_str()).or_insert(at);
        }
        let partial = self.not_whole();
        // One that is not placed whole may be what defeated its target.
        let undrawn: Vec<(&str, SacmElement<'_>, &str)> = (partial.iter())
            .filter_map(|id| {
                let challenge = self
                    .case
                    .document
                    .get(id)
                    .filter(|each| each.is_counter())?;
                let target = challenge.target()?;
                (!self.is_defeated_challenge(challenge)).then_some((
                    *id,
                    challenge,
                    target.as_str(),
                ))
            })
            .collect();
        let lines = challenged_lines(view, undrawn.iter().map(|(.., target)| *target));
        // An away element is the element it repeats.
        let of =
            |id: &'a str| -> &'a str { self.original(id).map_or(id, |(original, _)| original) };
        let is_defeated = |id: &str| {
            (place.get(id)).is_some_and(|&at| view.nodes[at].defeated)
                || (lines.get(id)).is_some_and(|lines| lines.iter().any(|line| line.defeated))
        };
        // One that several make together is defeated when the whole of it is,
        // not one of them alone (SCCG 0.20.0).
        let mut whole: HashMap<&str, bool> = HashMap::new();
        let standing: Vec<(&Edge, bool)> = (challenges(view).into_iter())
            .map(|(edge, standing)| {
                let id = edge.relationship.as_str();
                let defeated = *whole.entry(id).or_insert_with(|| {
                    (self.case.document.get(id))
                        .map_or(standing == Standing::Defeated, |challenge| {
                            self.is_defeated_challenge(challenge)
                        })
                });
                (edge, edge.defeated || defeated)
            })
            .collect();
        // The challengers whose line to a relationship `relationship` is: a
        // challenge of it is one of theirs.
        let challengers = |relationship: &str| {
            (lines.get(relationship).into_iter().flatten().copied())
                .filter(|line| line.to_relationship)
        };
        // The challenges of each that are not defeated.
        let mut against: HashMap<&str, Sole> = HashMap::new();
        for (edge, defeated) in &standing {
            // One of several who is defeated did not do it beside the others.
            if !defeated && !is_defeated(&edge.from) {
                let had = against.entry(of(&edge.to)).or_default();
                had.add(&edge.relationship, &edge.from);
            }
        }
        for (id, challenge, target) in &undrawn {
            let node = place.get_key_value(target).map(|(id, _)| of(id));
            let had = against.entry(node.unwrap_or(target)).or_default();
            let sources = challenge.sources();
            for from in sources.iter().filter(|from| !self.is_lost(from.as_str())) {
                had.add(id, from.as_str());
            }
            if sources.is_empty() {
                had.add(id, id);
            }
        }
        // Those of a challenger's line are of the challenger too, whether
        // or not the line is drawn.
        let of_lines: Vec<(&str, Sole)> = (against.iter())
            .filter(|(id, _)| !place.contains_key(*id))
            .map(|(id, had)| (*id, had.clone()))
            .collect();
        for (relationship, had) in of_lines {
            let held = (self.case.document.get(relationship)).filter(|each| {
                each.is_counter()
                    && (each.target()).is_some_and(|of| !place.contains_key(of.as_str()))
            });
            for from in held.iter().flat_map(|each| each.sources()) {
                if let Some((from, _)) = place.get_key_value(from.as_str()) {
                    against.entry(of(from)).or_default().merge(&had);
                }
            }
        }
        // Of a challenger's line, by the challenger where that is defeated.
        let stands = |id: &'a str| {
            let one = || against.get(of(id)).is_some_and(Sole::is_one);
            is_defeated(id).then(|| one().then_some("sustained"))
        };
        let mut undefeated: HashMap<(&str, Option<&str>), Option<&'static str>> = HashMap::new();
        for (edge, _) in &standing {
            let to = edge.to.as_str();
            if undefeated.contains_key(&(to, None)) {
                continue;
            }
            let itself = stands(to).unwrap_or(Some("open"));
            undefeated.insert((to, None), itself);
            for line in challengers(to) {
                let from = line.from.as_str();
                undefeated.insert((to, Some(from)), stands(from).unwrap_or(itself));
            }
        }
        let mut astray: HashSet<String> = HashSet::new();
        if !partial.is_empty() {
            let mut drawn: HashSet<(&str, &str)> = HashSet::new();
            for (edge, _) in &standing {
                drawn.insert((&edge.relationship, &edge.from));
                if edge.to_relationship && partial.contains(edge.to.as_str()) {
                    astray.insert(edge.from.clone());
                }
            }
            for id in &partial {
                if let Some(each) = self.case.document.get(id).filter(|each| each.is_counter()) {
                    let sources = each.sources();
                    let from = sources.iter().map(|from| from.as_str());
                    astray.extend(
                        from.filter(|from| !drawn.contains(&(*id, *from)))
                            .map(str::to_owned),
                    );
                }
            }
            // What an away element challenges is a parent of its original.
            let of: Vec<String> = (astray.iter())
                .filter_map(|id| self.original(id))
                .map(|(original, _)| original.to_owned())
                .collect();
            astray.extend(of);
            // Nor is the parent of what a relationship puts under something
            // the view does not place: of each of its ends, and of its
            // strategy, that no line of it is drawn to. By an away element,
            // that of evidence for its support alone ([`Self::attaches`]).
            let mut under: HashSet<(&str, &str)> = HashSet::new();
            for edge in view
                .edges
                .iter()
                .filter(|edge| partial.contains(edge.relationship.as_str()))
            {
                under.extend(hangs(edge).map(|(node, ..)| (edge.relationship.as_str(), node)));
            }
            for id in &partial {
                // One of artifacts, or that cites another, puts nothing under
                // anything, placed whole or not.
                let held = (self.case.document.get(id)).filter(|each| {
                    let artifacts = matches!(
                        each.kind(),
                        SacmKind::AssertedArtifactSupport | SacmKind::AssertedArtifactContext
                    );
                    !each.is_counter() && !each.is_citation() && !artifacts
                });
                let Some(each) = held else { continue };
                // One left as read from the GSN Metamodel has its premises as
                // its targets.
                let turned = in_gsn_direction(self.case.document, each);
                let sources = each.sources();
                let below = if turned { each.targets() } else { sources };
                let ends = below.iter().chain(each.reasoning());
                // Its sources are then parents, one of them missing among them.
                let unknown = turned && sources.iter().any(|of| !place.contains_key(of.as_str()));
                for end in ends.map(|end| end.as_str()) {
                    if !place.contains_key(end) || !unknown && under.contains(&(*id, end)) {
                        continue;
                    }
                    if each.kind() != SacmKind::AssertedContext
                        && let Some((original, true)) = self.original(end)
                    {
                        astray.insert(original.to_owned());
                    }
                    astray.insert(end.to_owned());
                }
            }
        }
        Disputes {
            challenges: standing,
            undefeated,
            lines,
            place,
            astray,
        }
    }

    /// `CHALLENGES`: each challenge of the node, and of each relationship it
    /// is an end of, once for each challenger and what it challenges, in
    /// argument order of the challengers: first that of the node, then those
    /// of its relationships by their ends; then the same of each away
    /// element that repeats the node, `recorded_on` it, as an away element
    /// has no packet of its own. A challenge of the line from a challenger to
    /// a relationship is one of that challenger, as the line has no element
    /// at its other end. A challenge the view could not place whole is
    /// counted as left out.
    fn challenges(&self) -> Built {
        let view = self.case.view;
        let at = self.repeats();
        let disputes = self.disputes();
        // Each relationship with a line at one of them.
        let mut near: HashSet<&str> = HashSet::new();
        for edge in &view.edges {
            if ends(edge).any(|end| at.contains_key(end)) {
                near.insert(&edge.relationship);
            }
        }
        // The challenges that are of any of them, by challenger.
        let mut by: BTreeMap<usize, Vec<(&Edge, bool)>> = BTreeMap::new();
        let mut unplaced: BTreeSet<&str> = BTreeSet::new();
        for &(challenge, defeated) in &disputes.challenges {
            let of = challenge.to.as_str();
            let is_of = if challenge.to_relationship {
                near.contains(of)
            } else {
                at.contains_key(of)
            };
            if !is_of {
                continue;
            }
            // The view draws no line from what it does not draw.
            match disputes.place.get(challenge.from.as_str()) {
                Some(&challenger) => by
                    .entry(challenger)
                    .or_default()
                    .push((challenge, defeated)),
                None => {
                    unplaced.insert(&challenge.relationship);
                }
            }
        }
        unplaced.extend(self.challenges_unplaced(&at, &near));
        // A relationship of many ends with many challengers has a row for
        // each pair: a challenger's are held at a time, and only those that
        // are sent are written out.
        let most = (self.case.catalogue.data_package(CHALLENGES))
            .and_then(|package| package.max_items.get("challenges"))
            .map_or(usize::MAX, |most| *most as usize);
        let mut past = 0;
        let mut said: Vec<Value> = Vec::new();
        for (challenger, challenges) in by {
            // By the away element it is on and what is challenged.
            type Of<'e> = (Option<usize>, Option<Order<'e>>);
            type Row<'e> = (Option<&'e Edge>, Said);
            let mut rows: BTreeMap<Of<'_>, Row<'_>> = BTreeMap::new();
            // However often the case holds one, it is one.
            let mut once: BTreeMap<(&str, bool), Defeats> = BTreeMap::new();
            for (challenge, defeated) in challenges {
                let of = (challenge.to.as_str(), challenge.to_relationship);
                once.entry(of).or_default().add(defeated);
            }
            for ((of, to_relationship), had) in once {
                if !to_relationship {
                    let row = rows.entry((at[of], None)).or_default();
                    row.1.add(disputes.resolution(of, None, had));
                    continue;
                }
                for line in disputes.lines.get(of).into_iter().flatten().copied() {
                    // At the node itself, it is not on an away element.
                    let away = ends(line).filter_map(|end| at.get(end).copied()).min();
                    if let Some(away) = away {
                        let resolution = disputes.resolution(of, Some(line), had);
                        let line = (!line.to_relationship).then_some(line);
                        let of = (away, line.map(|line| disputes.order(line)));
                        let row = rows.entry(of).or_insert((line, Said::default()));
                        row.1.add(resolution);
                    }
                }
            }
            let left = most - said.len();
            past += rows.len().saturating_sub(left);
            for ((away, _), (line, resolution)) in rows.into_iter().take(left) {
                let mut each = self.element(&view.nodes[challenger]);
                if let Some(line) = line {
                    each["relationship"] = relationship(line);
                }
                if let Some(resolution) = resolution.agreed() {
                    each["resolution"] = json!(resolution);
                }
                if let Some(away) = away {
                    each["recorded_on"] = json!(view.nodes[away].id);
                }
                said.push(each);
            }
        }
        let fields = Map::from_iter([("challenges".to_owned(), Value::Array(said))]);
        Built::Short(fields, "challenges", unplaced.len() + past)
    }

    /// Whether a counter relationship is declared defeated, or each of its
    /// challengers is, drawn or not.
    fn is_defeated_challenge(&self, challenge: SacmElement<'_>) -> bool {
        let sources = challenge.sources();
        challenge.assertion_declaration() == Some(AssertionDeclaration::Defeated)
            || !sources.is_empty() && sources.iter().all(|id| self.is_lost(id.as_str()))
    }

    /// Whether the element `id` is defeated, drawn or not.
    fn is_lost(&self, id: &str) -> bool {
        self.node(id).is_some_and(|node| node.defeated)
            || (self.case.document.get(id)).is_some_and(|each| {
                each.assertion_declaration() == Some(AssertionDeclaration::Defeated)
            })
    }

    /// The relationships with an end, or a reasoning, that is not drawn.
    fn not_whole(&self) -> HashSet<&'a str> {
        let view = self.case.view;
        (view.findings.iter())
            .filter(|finding| finding.code == af_gsn::view::Code::EndNotPlaced)
            .map(|finding| finding.element.as_str())
            .chain(view.unplaced.iter().map(|each| each.id.as_str()))
            .collect()
    }

    /// The challenges of `at` or of a line at them, drawn (`near`) or not,
    /// that the view did not draw from every challenger they name, or whose
    /// line it did not draw whole: what that line joins is then not all
    /// said.
    fn challenges_unplaced<'b>(
        &'b self,
        at: &HashMap<&str, Option<usize>>,
        near: &HashSet<&str>,
    ) -> Vec<&'b str> {
        let view = self.case.view;
        let document = self.case.document;
        let is_at = |id: &str| at.contains_key(id);
        let partial = self.not_whole();
        if partial.is_empty() {
            return Vec::new();
        }
        let of_partial = (view.edges.iter())
            .filter(|edge| {
                edge.kind == EdgeKind::Challenge
                    && edge.to_relationship
                    && partial.contains(edge.to.as_str())
            })
            .map(|edge| edge.relationship.as_str());
        let mut missing: BTreeSet<&str> = (partial.iter().copied())
            .chain(of_partial)
            .filter(|id| {
                let Some(challenge) = document.get(id).filter(|each| each.is_counter()) else {
                    return false;
                };
                challenge.target().is_some_and(|target| {
                    let target = target.as_str();
                    is_at(target)
                        || near.contains(target)
                        || document.get(target).is_some_and(|line| {
                            line.target().is_some_and(|end| is_at(end.as_str()))
                                || line.reasoning().is_some_and(|end| is_at(end.as_str()))
                                || line.sources().iter().any(|end| is_at(end.as_str()))
                        })
                })
            })
            .collect();
        // Not one whose challengers are all drawn, and its line whole: what
        // was not placed of it is another end.
        if !missing.is_empty() {
            let drawn: HashSet<(&str, &str)> = (view.edges.iter())
                .filter(|edge| missing.contains(edge.relationship.as_str()))
                .map(|edge| (edge.relationship.as_str(), edge.from.as_str()))
                .collect();
            missing.retain(|id| {
                document.get(id).is_none_or(|challenge| {
                    let sources = challenge.sources();
                    let of = challenge.target();
                    of.is_some_and(|target| partial.contains(target.as_str()))
                        || sources.is_empty()
                        || sources
                            .iter()
                            .any(|end| !drawn.contains(&(*id, end.as_str())))
                })
            });
        }
        missing.into_iter().collect()
    }

    /// Each claim and strategy the support of `starts` reaches that is left
    /// undeveloped on purpose, by its place, with its fewest links down and
    /// the starts it is reached from: marked so, whether or not something
    /// supports it. A goal marked to be supported by contract is only while
    /// no contract does, which is what its mark waits for (R29). Not the
    /// starts, nor an away goal whose goal the case holds: that is reached
    /// through it.
    fn undeveloped(&self, starts: &BTreeSet<usize>) -> BTreeMap<usize, (usize, Vec<&'a str>)> {
        let view = self.case.view;
        // A contract supports a goal whether or not a reference to it is
        // drawn. The rest of EVIDENCE_PATH goes by references alone, as the
        // evidence trace does (V16, V27).
        let mut down = self.support().0.clone();
        let contracts = support_by_contracts(self.case.document, view);
        for (goal, top) in &contracts {
            down.link(goal, top);
        }
        let by_contract: HashSet<&str> = contracts.iter().map(|(goal, _)| *goal).collect();
        let open = |i: usize| {
            let node = &view.nodes[i];
            let away = node.away.as_ref();
            matches!(node.kind, NodeKind::Goal | NodeKind::Strategy)
                && (node.undeveloped
                    || node.supported_by_contract && !by_contract.contains(node.id.as_str()))
                && !starts.contains(&i)
                && !away.is_some_and(|away| down.index.contains_key(away.cites.as_str()))
        };
        let mut found: BTreeMap<usize, (usize, Vec<&str>)> = BTreeMap::new();
        for &start in starts {
            let walk = down.walk(start, open, |_| false, |_| true);
            for i in walk.kept.iter().copied().filter(|&i| open(i)) {
                let (least, origins) = found.entry(i).or_insert((usize::MAX, Vec::new()));
                *least = (*least).min(walk.depth[i]);
                origins.push(&view.nodes[start].id);
            }
        }
        found
    }

    /// The node's open findings the session filed while it had another role
    /// ([`Selected::findings_of_another_role`]).
    fn findings_of_another_role(&self) -> Vec<Value> {
        (self.sources.review.findings().iter())
            .filter(|finding| {
                finding.node == self.node.id
                    && self.sources.current.contains(&finding.id)
                    && finding.filed_against.role != self.role.as_str()
                    && finding.is_open_in(self.case.view)
            })
            .map(|finding| {
                let mut said = json!({ "finding_id": finding.id });
                if let Some(role) = known_role(&finding.filed_against.role) {
                    said["element_role"] = json!(role.as_str());
                }
                said
            })
            .collect()
    }

    /// The assurance claim points that show the node, in the view's order
    /// (E11): the node is the confidence claim a relationship's `metaClaim`
    /// names.
    fn acps(&self) -> impl Iterator<Item = &'a af_gsn::view::Acp> + use<'a, '_> {
        self.case
            .view
            .acps
            .iter()
            .filter(|acp| acp.claim == self.node.id)
    }

    /// The `from` ends, each once, of the assurance claim points whose
    /// confidence claim is `claim`, on a line an ACP is drawn on (E11).
    fn acp_froms(&self, claim: &str) -> Vec<String> {
        let mut froms: Vec<String> = Vec::new();
        for acp in self.case.view.acps.iter().filter(|acp| acp.claim == claim) {
            let drawn = self.case.view.edges.iter().any(|edge| {
                edge.relationship == acp.relationship
                    && edge.from == acp.from
                    && edge.to == acp.to
                    && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
            });
            if drawn && !froms.iter().any(|had| had == &acp.from) {
                froms.push(acp.from.clone());
            }
        }
        froms
    }

    /// Each assurance claim point that shows the node, with its line (V33).
    fn acp_of(&self) -> Vec<AcpOf> {
        self.acps()
            .filter_map(|acp| {
                let edge = self.case.view.edges.iter().find(|edge| {
                    edge.relationship == acp.relationship
                        && edge.from == acp.from
                        && edge.to == acp.to
                })?;
                let relationship_type = match edge.kind {
                    EdgeKind::SupportedBy => "SupportedBy",
                    EdgeKind::InContextOf => "InContextOf",
                    // E11 draws an ACP on no other line.
                    EdgeKind::Challenge | EdgeKind::Neutral => return None,
                };
                Some(AcpOf {
                    relationship: acp.relationship.clone(),
                    relationship_type: relationship_type.to_owned(),
                    from: self.element(self.node(&acp.from)?),
                    to: self.element(self.node(&acp.to)?),
                })
            })
            .collect()
    }

    /// An element as a list of a package gives it. An away element (R19,
    /// R25) is typed as the element it repeats, whose text it shows, and
    /// marked `away` with that element and the module it names: SCCG's
    /// element has no field for it (`element_types` names no away
    /// element; SCCG issue #29), and a field under another name is not
    /// read by the review, so it is sent beside the three published ones.
    /// Both it and a module or contract reference carry `cites` (SCCG
    /// 0.12.0's `child_element` and `path_element`): the element it stands
    /// for, or the module or contract module a reference names (its
    /// argument package or binding).
    /// A defeated node, or an away element of one, is marked `defeated`
    /// the same way (DF3, DF7, DF10): the diagram draws GSN's cross on it.
    fn element(&self, node: &Node) -> Value {
        let typed = match &node.away {
            Some(away) => self.node(&away.cites).unwrap_or(node),
            None => node,
        };
        let (element_type, source_type) = gsn_type(self.case, typed);
        let mut element = match &node.away {
            None => json!({
                "element_id": node.id,
                "element_type": element_type,
                "text": text(node),
            }),
            Some(away) => json!({
                "element_id": node.id,
                "element_type": element_type,
                "text": text(node),
                "cites": away.cites,
                "away": {
                    "cites": away.cites,
                    "module": away.module,
                    "module_name": away.module_name,
                },
            }),
        };
        if let Some(name) = own_name(node) {
            element["name"] = json!(name);
        }
        if let Some(source_type) = source_type
            && let Some(map) = element.as_object_mut()
        {
            map.insert("source_type".to_owned(), json!(source_type));
        }
        if let Some(reference) = &node.reference
            && let Some(map) = element.as_object_mut()
        {
            map.insert("cites".to_owned(), json!(reference.names));
        }
        if node.defeated
            && let Some(map) = element.as_object_mut()
        {
            map.insert("defeated".to_owned(), json!(true));
        }
        element
    }

    /// An element as a list gives it when `edge` puts it there, marked
    /// `line_defeated` when that line is defeated (DF4, DF10): a defeated
    /// relationship supports, or gives context to, nothing while the
    /// defeat stands, and the reviewer is told, as the diagram crosses it.
    fn element_by(&self, node: &Node, edge: &Edge) -> Value {
        let mut element = self.element(node);
        if edge.defeated
            && let Some(map) = element.as_object_mut()
        {
            map.insert("line_defeated".to_owned(), json!(true));
        }
        element
    }

    /// The type of the node reviewed: its role's name, or, for an ACP's
    /// description, SCCG's for a confidence argument written as text.
    fn reviewed_type(&self) -> String {
        if af_sccg::described(self.case.view, &self.node.id) {
            return CONFIDENCE_ARGUMENT.to_owned();
        }
        element_type(self.case, self.role).unwrap_or_default()
    }

    fn selected(&self, definition: Option<&DataPackage>) -> Built {
        let mut map = Map::new();
        map.insert("element_id".to_owned(), json!(self.node.id));
        map.insert("element_type".to_owned(), json!(self.reviewed_type()));
        map.insert("text".to_owned(), json!(text(self.node)));
        if let Some(name) = own_name(self.node)
            && definition.is_some_and(|package| package.has_field("name"))
        {
            map.insert("name".to_owned(), json!(name));
        }
        // SCCG's `undeveloped` is notation-neutral, "deliberately marked
        // undeveloped": a goal to be supported by contract is left without
        // support here on purpose too (R29, MX18).
        if definition.is_some_and(|package| package.has_field("undeveloped")) {
            map.insert("undeveloped".to_owned(), json!(self.node.needs_support()));
        }
        Built::Fields(map)
    }

    /// Every element the node is directly attached to, once, in argument
    /// order (V21): each as an element, with `relationship_type`, `module`
    /// in a case of several modules, and `line_defeated` where every line
    /// that puts the node under it is defeated (DF4). A challenge's parent
    /// is what it challenges, with the challenge's `resolution`; of a
    /// relationship, both ends of each line of it, each with the
    /// `challenged_relationships` it is an end of; of a challenger's line to
    /// a relationship, that challenger alone. Empty at the top, and at
    /// the top of a confidence argument, which `CONFIDENCE_OF` ties to the
    /// case.
    fn parent(&self) -> Built {
        let view = self.case.view;
        let modular = modular(view);
        let disputes = self.disputes();
        let node = self.node.id.as_str();
        // Who makes its challenges: itself, and each away element of it.
        let makers = self.repeats();
        let mut found = self.parents(node);
        let mut challenged: BTreeMap<Order<'_>, (&Edge, Said)> = BTreeMap::new();
        // What it challenges itself, and each challenger whose line to a
        // relationship it does.
        let mut direct: HashMap<&str, Said> = HashMap::new();
        let mut once: BTreeMap<(&str, &str, bool), Defeats> = BTreeMap::new();
        // Whether each challenge line of a relationship a parent is an end
        // of is defeated.
        let mut by_lines: HashMap<&str, Defeats> = HashMap::new();
        let mut drawn: BTreeMap<&str, Defeats> = BTreeMap::new();
        for (edge, defeated) in &disputes.challenges {
            if makers.contains_key(edge.from.as_str()) {
                let of = (edge.from.as_str(), edge.to.as_str(), edge.to_relationship);
                once.entry(of).or_default().add(*defeated);
                if edge.to_relationship {
                    drawn.entry(&edge.to).or_default().add(edge.defeated);
                }
            }
        }
        for (of, defeats) in drawn {
            for line in disputes.lines.get(of).into_iter().flatten() {
                for end in ends(line) {
                    let had = by_lines.entry(end).or_default();
                    had.some |= defeats.some;
                    had.others |= defeats.others;
                }
            }
        }
        for ((_, of, to_relationship), had) in once {
            if !to_relationship {
                let resolution = disputes.resolution(of, None, had);
                direct.entry(of).or_default().add(resolution);
                continue;
            }
            for line in disputes.lines.get(of).into_iter().flatten() {
                let resolution = disputes.resolution(of, Some(line), had);
                if line.to_relationship {
                    direct.entry(&line.from).or_default().add(resolution);
                    if !found.iter().any(|(each, _)| *each == line.from) {
                        found.push((line.from.clone(), "Challenges"));
                    }
                    continue;
                }
                let had = challenged.entry(disputes.order(line));
                had.or_insert((line, Said::default())).1.add(resolution);
                for end in ends(line) {
                    if !found.iter().any(|(each, _)| each == end) {
                        found.push((end.to_owned(), CHALLENGED_END));
                    }
                }
            }
        }
        let found = in_argument_order(view, found);
        // A parent the view draws no node for is not dropped: the list
        // would claim fewer parents than the case has (PK2).
        if found.iter().any(|(id, _)| self.node(id).is_none()) || disputes.astray.contains(node) {
            return no_carrier("PARENT");
        }
        let elements: Vec<Value> = found
            .into_iter()
            .filter_map(|(id, kind)| {
                let parent = self.node(&id)?;
                let mut element = self.element(parent);
                if let Some(map) = element.as_object_mut() {
                    if modular && let Some(module) = &parent.module {
                        map.insert("module".to_owned(), json!(module));
                    }
                    let of_it = direct.get(id.as_str());
                    // One it is under in another way too is said to be
                    // challenged, whichever line is drawn first.
                    let kind = if of_it.is_some() { "Challenges" } else { kind };
                    map.insert("relationship_type".to_owned(), json!(kind));
                    if let Some(resolution) = of_it.and_then(|said| said.agreed()) {
                        map.insert("resolution".to_owned(), json!(resolution));
                    }
                    let at_it: Vec<Value> = challenged
                        .values()
                        .filter(|(line, _)| ends(line).any(|end| end == id))
                        .map(|(line, resolution)| {
                            let mut said = relationship(line);
                            if let Some(resolution) = resolution.agreed() {
                                said["resolution"] = json!(resolution);
                            }
                            said
                        })
                        .collect();
                    if !at_it.is_empty() {
                        map.insert("challenged_relationships".to_owned(), json!(at_it));
                    }
                    let mut lines = self.lines_to_parent(node, &id, |_| true);
                    if let Some(had) = by_lines.get(id.as_str()) {
                        lines.some |= had.some;
                        lines.others |= had.others;
                    }
                    if lines.all() {
                        map.insert("line_defeated".to_owned(), json!(true));
                    }
                }
                Some(element)
            })
            .collect();
        fields([("parent_elements", Value::Array(elements))])
    }

    /// Each assurance claim point that names the node as its confidence
    /// claim (V33): `CONFIDENCE_OF`'s `assurance_claim_points`, each with
    /// its relationship's kind and ends. Forge draws an ACP only on a
    /// relationship (E11), so `from` is always there. Empty for any other
    /// node.
    fn confidence_of(&self) -> Built {
        let points: Vec<Value> = self
            .acp_of()
            .into_iter()
            .map(|acp| {
                json!({
                    "relationship_type": acp.relationship_type,
                    "from": acp.from,
                    "to": acp.to,
                    "relationship": acp.relationship,
                })
            })
            .collect();
        fields([("assurance_claim_points", Value::Array(points))])
    }

    fn children(&self) -> Built {
        let view = self.case.view;
        let mut elements = Vec::new();
        let mut kinds = Vec::new();
        let supported = view.edges.iter().filter(|edge| {
            edge.kind == EdgeKind::SupportedBy && edge.from == self.node.id && !edge.to_relationship
        });
        for edge in supported {
            if let Some(child) = self.node(&edge.to) {
                elements.push(self.element_by(child, edge));
                kinds.push(json!("SupportedBy"));
            }
        }
        // A challenge is not a child (SCCG 0.12.1, V22): it is reviewed in
        // its own packet, under challenge_review, with what it challenges
        // as its PARENT.
        fields([
            ("child_elements", Value::Array(elements)),
            ("relationship_types", Value::Array(kinds)),
        ])
    }

    /// The nodes `of`'s `InContextOf` lines reach, by kind: contexts (a
    /// term context, and a node whose kind is not known, among them),
    /// assumptions, justifications.
    fn context_of(&self, of: &str) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
        let view = self.case.view;
        let mut lines: Vec<_> = view
            .edges
            .iter()
            .filter(|edge| {
                edge.kind == EdgeKind::InContextOf && edge.from == of && !edge.to_relationship
            })
            .collect();
        // Keep each line with its target (including defeat), in argument
        // order before the package's per-field limits are applied. Of two
        // lines to one target, one not defeated is kept: the target is
        // context while any line that puts it there stands.
        lines.sort_by_cached_key(|edge| {
            (
                view.nodes.iter().position(|node| node.id == edge.to),
                edge.defeated,
            )
        });
        lines.dedup_by(|a, b| a.to == b.to);
        self.context_in(lines.into_iter(), |id| self.node(id))
    }

    /// The nodes `lines` reach, by kind, as [`Self::context_of`] gives them.
    fn context_in<'e>(
        &self,
        lines: impl Iterator<Item = &'e Edge>,
        node: impl Fn(&str) -> Option<&'a Node>,
    ) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
        let (mut contexts, mut assumptions, mut justifications) =
            (Vec::new(), Vec::new(), Vec::new());
        for edge in lines {
            let Some(target) = node(&edge.to) else {
                continue;
            };
            let element = self.element_by(target, edge);
            match target.kind {
                NodeKind::Assumption => assumptions.push(element),
                NodeKind::Justification => justifications.push(element),
                _ => contexts.push(element),
            }
        }
        (contexts, assumptions, justifications)
    }

    fn direct_context(&self) -> Built {
        let (contexts, assumptions, justifications) = self.context_of(&self.node.id);
        fields([
            ("context_elements", Value::Array(contexts)),
            ("assumptions", Value::Array(assumptions)),
            ("justifications", Value::Array(justifications)),
        ])
    }

    /// The contexts and assumptions of every ancestor, reached by following
    /// parents up along every path (PK5), each an `inherited_element`:
    /// `distance`, the fewest links up to an ancestor it is attached to (1
    /// for a parent), and `through`, the node's parents whose ways up reach
    /// an ancestor it is attached to, in `PARENT`'s order. A challenge of a
    /// relationship starts from the end each line of it leaves alone: the
    /// relationship's scope comes through that. At the top of a
    /// confidence argument, where the claim has no parent, each assurance
    /// claim point's `from` end stands in for a parent, in
    /// `CONFIDENCE_OF`'s order; so it does for a confidence claim above the
    /// node (SCCG 0.12.0). Each ancestor is visited once from each parent,
    /// so a cycle ends the walk, and the node is never its own ancestor.
    /// Each item is listed once, nearest first, then in argument order.
    fn inherited_context(&self) -> Built {
        let view = self.case.view;
        let Disputes { lines, astray, .. } = self.disputes();
        // Nor is the scope of what is not known to be a parent (`parent`).
        if astray.contains(&self.node.id) {
            return no_carrier("INHERITED_CONTEXT");
        }
        let mut up = self.parents(&self.node.id);
        for (_, from) in (view.edges.iter())
            .flat_map(|edge| self.scopes(lines, edge))
            .filter(|(challenger, _)| *challenger == self.node.id)
        {
            if !up.iter().any(|(each, _)| each == from) {
                up.push((from.to_owned(), CHALLENGED_END));
            }
        }
        let placed = |kind: &str| matches!(kind, "SupportedBy" | "InContextOf");
        let is_placed = (view.edges.iter())
            .flat_map(|edge| self.attaches(edge))
            .any(|(node, _, kind)| node == self.node.id && placed(kind));
        let mut starts: Vec<String> = (in_argument_order(view, up).into_iter())
            .map(|(id, _)| id)
            .collect();
        if !is_placed {
            for acp in self.acp_of() {
                if let Some(from) = acp.from["element_id"].as_str()
                    && !starts.iter().any(|had| had == from)
                {
                    starts.push(from.to_owned());
                }
            }
        }
        // The case read once, so the walk costs no more than its reach on a
        // large case: each node by id with its place in argument order,
        // what each hangs from, and the InContextOf lines leaving each.
        // The first node of an id, as `Case::node` finds it.
        let mut nodes: HashMap<&str, (usize, &Node)> = HashMap::new();
        for (at, node) in view.nodes.iter().enumerate() {
            nodes.entry(node.id.as_str()).or_insert((at, node));
        }
        let mut hangs_from: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut hung: HashSet<(&str, &str)> = HashSet::new();
        let mut supports: HashSet<&str> = HashSet::new();
        let mut context_lines: HashMap<&str, Vec<&Edge>> = HashMap::new();
        for edge in &view.edges {
            supports.extend(
                (self.attaches(edge)).filter_map(|(node, _, kind)| placed(kind).then_some(node)),
            );
            let above = (self.attaches(edge)).map(|(node, parent, _)| (node, parent));
            for (node, parent) in above.chain(self.scopes(lines, edge)) {
                if hung.insert((node, parent)) {
                    hangs_from.entry(node).or_default().push(parent);
                }
            }
            if edge.kind == EdgeKind::InContextOf && !edge.to_relationship {
                context_lines
                    .entry(edge.from.as_str())
                    .or_default()
                    .push(edge);
            }
        }
        // What an ancestor hangs from: its parents, and, for a confidence
        // claim that supports and qualifies nothing, its claim points' `from`
        // ends, so everything below a confidence argument reads the scope of
        // what it is about (SCCG 0.12.0), whatever it challenges (0.20.0).
        let mut froms: HashMap<String, Vec<String>> = HashMap::new();
        let mut ups = |at: &str| -> Vec<String> {
            let found = hangs_from.get(at).into_iter().flatten();
            let mut all: Vec<String> = found.map(|id| (*id).to_owned()).collect();
            if !supports.contains(at) {
                let more = (froms.entry(at.to_owned())).or_insert_with(|| self.acp_froms(at));
                all.extend(more.iter().cloned());
            }
            all
        };
        // Each ancestor once, in the order first reached, with its fewest
        // links up and the starts whose ways up reach it.
        let mut ancestors: Vec<(String, u64, BTreeSet<usize>)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        for (from, start) in starts.iter().enumerate() {
            if *start == self.node.id {
                continue;
            }
            let mut seen: HashSet<String> = HashSet::from([self.node.id.clone(), start.clone()]);
            let mut queue: VecDeque<(String, u64)> = VecDeque::from([(start.clone(), 1)]);
            while let Some((at, distance)) = queue.pop_front() {
                if !nodes.contains_key(at.as_str()) {
                    continue;
                }
                match index.get(&at) {
                    Some(&known) => {
                        let (_, least, through) = &mut ancestors[known];
                        *least = (*least).min(distance);
                        through.insert(from);
                    }
                    None => {
                        index.insert(at.clone(), ancestors.len());
                        ancestors.push((at.clone(), distance, BTreeSet::from([from])));
                    }
                }
                for next in ups(&at) {
                    if seen.insert(next.clone()) {
                        queue.push_back((next, distance + 1));
                    }
                }
            }
        }
        if ancestors.iter().any(|(at, ..)| astray.contains(at)) {
            return no_carrier("INHERITED_CONTEXT");
        }
        let mut lists: [Vec<(Value, u64, BTreeSet<usize>)>; 2] = [Vec::new(), Vec::new()];
        let mut listed: [HashMap<String, usize>; 2] = [HashMap::new(), HashMap::new()];
        for (at, distance, through) in &ancestors {
            let lines = context_lines
                .get(at.as_str())
                .into_iter()
                .flatten()
                .copied();
            let (found, assumed, _) =
                self.context_in(lines, |id| nodes.get(id).map(|(_, node)| *node));
            for ((list, index), more) in lists.iter_mut().zip(&mut listed).zip([found, assumed]) {
                for each in more {
                    let Some(id) = each["element_id"].as_str().map(str::to_owned) else {
                        continue;
                    };
                    // Never the node itself: its own are DIRECT_CONTEXT.
                    if id == self.node.id {
                        continue;
                    }
                    // Each once, at its nearest ancestor, through every
                    // start whose way up reaches an ancestor it is on.
                    if let Some(&known) = index.get(&id) {
                        let (_, least, by) = &mut list[known];
                        *least = (*least).min(*distance);
                        by.extend(through.iter().copied());
                        continue;
                    }
                    index.insert(id, list.len());
                    list.push((each, *distance, through.clone()));
                }
            }
        }
        // Nearest first by distance, then in argument order (SCCG 0.12.0).
        let position = |item: &Value| {
            item["element_id"]
                .as_str()
                .and_then(|id| nodes.get(id))
                .map_or(usize::MAX, |(at, _)| *at)
        };
        let [contexts, assumptions] = lists.map(|mut list| {
            list.sort_by_key(|(item, distance, _)| (*distance, position(item)));
            list.into_iter()
                .map(|(mut item, distance, through)| {
                    if let Some(map) = item.as_object_mut() {
                        map.insert("distance".to_owned(), json!(distance));
                        let through: Vec<&String> = through
                            .iter()
                            .filter_map(|from| starts.get(*from))
                            .collect();
                        map.insert("through".to_owned(), json!(through));
                    }
                    item
                })
                .collect::<Vec<Value>>()
        });
        fields([
            ("ancestor_context", Value::Array(contexts)),
            ("ancestor_assumptions", Value::Array(assumptions)),
        ])
    }

    /// For a claim, every Strategy its support lines reach; for any other
    /// node, every parent that is a Strategy (V25): `strategy_elements`, in
    /// argument order, each with its `strategy_context`, sent even when it
    /// is empty, and marked as `CHILDREN` and `PARENT` mark an element:
    /// `defeated`, its `away` mark, and `line_defeated` where every line
    /// between the node and the strategy is defeated (DF4, DF10).
    fn strategy(&self) -> Built {
        let view = self.case.view;
        let claim = matches!(self.role, Role::Claim | Role::Challenge);
        let found: Vec<(String, &'static str)> = if claim {
            view.edges
                .iter()
                .filter(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == self.node.id)
                .map(|edge| (edge.to.clone(), "SupportedBy"))
                .collect()
        } else {
            (view.edges.iter())
                .flat_map(|edge| self.attaches(edge))
                .filter(|(node, _, kind)| *node == self.node.id && *kind != "Challenges")
                .map(|(_, parent, kind)| (parent.to_owned(), kind))
                .collect()
        };
        let mut seen: HashSet<String> = HashSet::new();
        let found: Vec<(String, &'static str)> = found
            .into_iter()
            .filter(|(id, _)| seen.insert(id.clone()))
            .collect();
        let elements: Vec<Value> = in_argument_order(view, found)
            .into_iter()
            .filter_map(|(id, _)| self.node(&id))
            .filter(|node| node.kind == NodeKind::Strategy)
            .map(|strategy| {
                let mut map = self
                    .element(strategy)
                    .as_object()
                    .cloned()
                    .unwrap_or_default();
                // As CHILDREN and PARENT mark a line (DF4, DF10): every
                // line between the node and the strategy is defeated.
                let defeated = if claim {
                    let lines: Vec<&Edge> = view
                        .edges
                        .iter()
                        .filter(|edge| {
                            edge.kind == EdgeKind::SupportedBy
                                && edge.from == self.node.id
                                && edge.to == strategy.id
                                && !edge.to_relationship
                        })
                        .collect();
                    !lines.is_empty() && lines.iter().all(|edge| edge.defeated)
                } else {
                    let under = |kind: &str| kind != "Challenges";
                    self.lines_to_parent(&self.node.id, &strategy.id, under)
                        .all()
                };
                if defeated {
                    map.insert("line_defeated".to_owned(), json!(true));
                }
                let (contexts, assumptions, justifications) = self.context_of(&strategy.id);
                let attached: Vec<Value> = contexts
                    .into_iter()
                    .chain(assumptions)
                    .chain(justifications)
                    .collect();
                map.insert("strategy_context".to_owned(), Value::Array(attached));
                Value::Object(map)
            })
            .collect();
        fields([("strategy_elements", Value::Array(elements))])
    }

    /// Evidence's own: the node and what it cites (V4, V18, V38). Not
    /// implemented for any other node: its evidence is `EVIDENCE_PATH`'s.
    fn evidence_item(&self) -> Built {
        if self.role != Role::Evidence {
            return no_carrier("EVIDENCE_ITEM");
        }
        let mut map = self
            .element(self.node)
            .as_object()
            .cloned()
            .unwrap_or_default();
        // SELECTED_EVIDENCE has it.
        map.remove("name");
        let found = cited(self.case.document, self.node);
        if !found.locations.is_empty() {
            map.insert("location".to_owned(), json!(found.locations.join("; ")));
        }
        if let Some(version) = found.version {
            map.insert("version".to_owned(), json!(version));
        }
        if let Some(date) = found.date {
            map.insert("date".to_owned(), json!(date));
        }
        if let Some(owner) = found.owner {
            map.insert("owner".to_owned(), json!(owner));
        }
        if let Some(status) = found.status {
            map.insert("status".to_owned(), json!(status));
        }
        Built::Fields(map)
    }

    /// Follow support backwards, through strategies and incoming citations
    /// of the selected report. A claim ends its own branch only.
    fn supported_claims(&self) -> Built {
        let view = self.case.view;
        let mut up = Routes::new(view);
        for edge in &view.edges {
            if edge.kind == EdgeKind::SupportedBy && !edge.defeated && !edge.to_relationship {
                up.link(&edge.to, &edge.from);
            }
        }
        for node in &view.nodes {
            if node.kind == NodeKind::Solution
                && let Some(away) = &node.away
            {
                up.link(&away.cites, &node.id);
            }
        }
        let roles = af_sccg::roles(view);
        // An away goal has no role here, as it is reviewed where it belongs
        // (V14), and is a claim the evidence supports all the same.
        let ends = |i: usize| {
            let node = &view.nodes[i];
            (node.kind == NodeKind::Goal && node.away.is_some())
                || matches!(
                    roles.get(node.id.as_str()),
                    Some(Role::Claim | Role::Challenge | Role::Justification)
                )
        };
        let mut claims = vec![];
        let mut intermediates = vec![];
        if let Some(&start) = up.index.get(self.node.id.as_str()) {
            let walk = up.walk(start, ends, ends, |i| {
                ends(i)
                    || view.nodes[i].kind == NodeKind::Strategy
                    || (view.nodes[i].kind == NodeKind::Solution && view.nodes[i].away.is_some())
            });
            for i in walk.ordered() {
                if i == start {
                    continue;
                }
                let mut item = self.element(&view.nodes[i]);
                item["via"] = json!(
                    walk.via[i]
                        .iter()
                        .map(|&j| &view.nodes[j].id)
                        .collect::<Vec<_>>()
                );
                if ends(i) {
                    if let Some(others) = self.other_evidence(&view.nodes[i], |id| {
                        walk.via[i].iter().any(|&j| view.nodes[j].id == id)
                    }) {
                        item[OTHER_EVIDENCE] = json!(others);
                    }
                    claims.push(item);
                } else {
                    intermediates.push(item);
                }
            }
        }
        let unresolved = self.unavailable(self.node).map(|cites| {
            let mut item = self.element(self.node);
            item["cites"] = json!(cites);
            item["citation_unavailable"] = json!(true);
            item
        });
        fields([
            ("supported_claims", Value::Array(claims)),
            ("intermediates", Value::Array(intermediates)),
            (
                "unresolved_references",
                Value::Array(unresolved.into_iter().collect()),
            ),
        ])
    }

    /// The evidence directly under `claim` but for what `on_route` says
    /// leads to the selected evidence, whole and in argument order. None
    /// when `claim` stands for an element developed elsewhere, or a node of
    /// no known kind, which may be evidence, is under it: what supports it
    /// is not known here, which is not the same as none.
    fn other_evidence(&self, claim: &Node, on_route: impl Fn(&str) -> bool) -> Option<Vec<&str>> {
        if claim.away.is_some() || claim.reference.is_some() || self.unavailable(claim).is_some() {
            return None;
        }
        let view = self.case.view;
        let under: HashSet<&str> = view
            .edges
            .iter()
            .filter(|edge| {
                edge.kind == EdgeKind::SupportedBy
                    && !edge.defeated
                    && !edge.to_relationship
                    && edge.from == claim.id
                    && !on_route(&edge.to)
            })
            .map(|edge| edge.to.as_str())
            .collect();
        let known = |id: &&str| {
            self.node(id)
                .is_some_and(|node| node.kind != NodeKind::Neutral)
        };
        if !under.iter().all(known) {
            return None;
        }
        Some(
            view.nodes
                .iter()
                .filter(|node| {
                    node.kind == NodeKind::Solution
                        && node.id != self.node.id
                        && under.contains(node.id.as_str())
                })
                .map(|node| node.id.as_str())
                .collect(),
        )
    }

    /// Each supported claim's other evidence cut at the catalogue's most for
    /// it, with the number left out beside it; the sum of those numbers.
    fn cut_other_evidence(&self, fields: &mut Map<String, Value>) -> usize {
        let most = self
            .case
            .catalogue
            .item_type("support_node")
            .and_then(|item| item.fields.get(OTHER_EVIDENCE))
            .and_then(|field| field.max_items);
        let (Some(most), Some(Value::Array(claims))) = (most, fields.get_mut("supported_claims"))
        else {
            return 0;
        };
        let most = most as usize;
        let mut cut = 0;
        for claim in claims {
            if let Some(Value::Array(ids)) = claim.get_mut(OTHER_EVIDENCE)
                && ids.len() > most
            {
                let left = ids.len() - most;
                ids.truncate(most);
                claim["other_evidence_omitted"] = json!(left);
                cut += left;
            }
        }
        cut
    }

    /// The other claims under each strategy the selected claim supports, by
    /// strategy and then claim in argument order. A defeated line supports
    /// nothing, so it makes no sibling (DF10).
    fn sibling_claims(&self) -> Built {
        let view = self.case.view;
        let lines: HashSet<(&str, &str)> = view
            .edges
            .iter()
            .filter(|edge| {
                edge.kind == EdgeKind::SupportedBy && !edge.defeated && !edge.to_relationship
            })
            .map(|edge| (edge.from.as_str(), edge.to.as_str()))
            .collect();
        let roles = af_sccg::roles(view);
        let mut siblings = Vec::new();
        for strategy in view.nodes.iter().filter(|node| {
            node.kind == NodeKind::Strategy
                && lines.contains(&(node.id.as_str(), self.node.id.as_str()))
        }) {
            for claim in view.nodes.iter().filter(|node| {
                node.id != self.node.id
                    && lines.contains(&(strategy.id.as_str(), node.id.as_str()))
                    && (roles.get(node.id.as_str()) == Some(&Role::Claim)
                        || (node.kind == NodeKind::Goal && node.away.is_some()))
            }) {
                let mut sibling = json!({
                    "strategy_id": strategy.id,
                    "element_id": claim.id,
                    "text": text(claim),
                });
                // As an element of a list says it (V34): a defeated claim
                // covers no case.
                if claim.defeated {
                    sibling["defeated"] = json!(true);
                }
                siblings.push(sibling);
            }
        }
        fields([("siblings", Value::Array(siblings))])
    }

    /// A citation into an unloaded file can be drawn neutral. Preserve the
    /// target without assigning an inferred GSN kind to that node.
    fn unavailable(&self, node: &Node) -> Option<String> {
        use sacm::model::ReferenceEnd;
        if let Some(away) = &node.away {
            return self.node(&away.cites).is_none().then(|| away.cites.clone());
        }
        if let Some(reference) = &node.reference {
            return (!reference.opens).then(|| reference.names.clone());
        }
        let element = self.case.document.get(&node.id)?;
        if let Some(href) = element.hrefs(ReferenceEnd::CitedElement).first() {
            return Some(href.fragment().to_owned());
        }
        if let Some(id) = element.cited_element()
            && self.case.document.get(id.as_str()).is_none()
        {
            return Some(id.as_str().to_owned());
        }
        // Of several artifacts, one that is here is what the node cites.
        let artifacts = element.references(ReferenceEnd::ReferencedArtifactElement);
        artifacts
            .iter()
            .all(|id| self.case.document.get(id.as_str()).is_none())
            .then(|| artifacts.first().map(|id| id.as_str().to_owned()))
            .flatten()
    }

    /// The support of the case, from what is supported to what supports it,
    /// across modules, and what each node cites that is not here. A defeated
    /// line supports nothing (DF10).
    fn support(&self) -> &Support<'a> {
        self.support.get_or_init(|| self.read_support())
    }

    fn read_support(&self) -> Support<'a> {
        let view = self.case.view;
        let mut down = Routes::new(view);
        for edge in &view.edges {
            if edge.kind == EdgeKind::SupportedBy && !edge.defeated && !edge.to_relationship {
                down.link(&edge.from, &edge.to);
            }
        }
        let mut unavailable = Vec::new();
        for node in &view.nodes {
            unavailable.push(self.unavailable(node));
            if let Some(away) = &node.away
                && node.kind == NodeKind::Goal
            {
                down.link(&node.id, &away.cites);
            }
            if let Some(reference) = &node.reference {
                for goal in
                    af_gsn::view::referenced_goals(self.case.document, view, &reference.names)
                {
                    down.link(&node.id, goal);
                }
            }
        }
        (down, unavailable)
    }

    /// Trace support separately per origin, then merge before applying limits.
    fn evidence_path(&self) -> Built {
        let view = self.case.view;
        let (down, unavailable) = self.support();
        // A goal an assurance claim point names is a claim, and its evidence
        // is its own: what it qualifies is not evidence for it.
        let justification = self.role == Role::Justification;
        let mut starts = BTreeSet::new();
        if let Some(&i) = down.index.get(self.node.id.as_str()) {
            starts.insert(i);
        }
        for edge in &view.edges {
            if justification
                && edge.kind == EdgeKind::InContextOf
                && !edge.defeated
                && edge.to == self.node.id
                && let Some(&i) = down.index.get(edge.from.as_str())
            {
                starts.insert(i);
            }
        }
        if justification {
            for from in self.acp_froms(&self.node.id) {
                if let Some(&i) = down.index.get(from.as_str()) {
                    starts.insert(i);
                }
            }
        }
        let solution = |i: usize| view.nodes[i].kind == NodeKind::Solution;
        let mut origins = vec![Vec::new(); view.nodes.len()];
        let mut distance = vec![usize::MAX; view.nodes.len()];
        for &start in &starts {
            // An unavailable citation is reported and does not end the way:
            // in a contract module an away goal has support of its own.
            let walk = down.walk(
                start,
                |i| solution(i) || unavailable[i].is_some(),
                solution,
                |_| true,
            );
            for i in walk.kept {
                if i != start || solution(i) || unavailable[i].is_some() {
                    origins[i].push(view.nodes[start].id.as_str());
                    distance[i] = distance[i].min(walk.depth[i]);
                }
            }
        }
        let mut ids: Vec<_> = (0..view.nodes.len())
            .filter(|&i| !origins[i].is_empty())
            .collect();
        ids.sort_by_key(|&i| (distance[i], i));
        let modular = modular(view);
        let item = |i: usize, origins: &[&str]| {
            let node = &view.nodes[i];
            let mut item = self.element(node);
            if modular && let Some(module) = &node.module {
                item["module"] = json!(module);
            }
            if let Some(cites) = &unavailable[i] {
                item["cites"] = json!(cites);
                // Evidence is reached, whether or not what it cites is here.
                if !solution(i) {
                    item["citation_unavailable"] = json!(true);
                }
            }
            if justification {
                item["support_origins"] = json!(origins);
            }
            item
        };
        let mut open: Vec<_> = self.undeveloped(&starts).into_iter().collect();
        open.sort_by_key(|(i, (depth, _))| (*depth, *i));
        let open = open.iter().map(|(i, (_, from))| item(*i, from)).collect();
        let mut path = Vec::new();
        let mut evidence = Vec::new();
        for i in ids {
            let item = item(i, &origins[i]);
            if solution(i) {
                evidence.push(item);
            } else {
                path.push(item);
            }
        }
        fields([
            ("path_elements", Value::Array(path)),
            ("evidence_items", Value::Array(evidence)),
            ("undeveloped_elements", Value::Array(open)),
        ])
    }

    /// Each term of the glossary the packet's texts use, its elements' names
    /// among them, in the glossary's order (L1 to L4).
    fn glossary(&self, named: &[String]) -> Built {
        let matcher = Matcher::new(self.sources.glossary);
        let used: BTreeSet<String> = named
            .iter()
            .filter_map(|id| self.node(id))
            .flat_map(|node| {
                let name = own_name(node).unwrap_or_default();
                [text(node), name.to_owned()]
            })
            .flat_map(|said| {
                let found = matcher.find(&said).into_iter();
                let found = found.map(|occurrence| occurrence.term.to_string());
                found.collect::<Vec<_>>()
            })
            .collect();
        let terms: Vec<Value> = self
            .sources
            .glossary
            .packages
            .iter()
            .flat_map(|package| &package.terms)
            .filter(|term| used.contains(&term.id))
            // A term with no definition has "" (contract 4.0.0's `term`).
            .map(|term| {
                json!({
                    "term": term.value,
                    "definition": term.definition.as_deref().unwrap_or_default(),
                })
            })
            .collect();
        fields([("terms", Value::Array(terms))])
    }

    /// The type of `finding`'s node when it was filed, by the role recorded
    /// then: that of the node now where it has that role still, so that the
    /// two differ only when the roles do. None for a word that is no role,
    /// which is the report's own text.
    fn type_filed_on(&self, finding: &crate::Finding) -> Option<String> {
        let then = known_role(&finding.filed_against.role)?;
        if finding.node == self.node.id && then == self.role {
            return Some(self.reviewed_type());
        }
        match self.node(&finding.node) {
            Some(node) if role(self.case.view, node) == Some(then) => {
                Some(gsn_type(self.case, node).0)
            }
            _ => element_type(self.case, then),
        }
    }

    /// The review's findings on the packet's elements but for those of the
    /// review the packet is read for (V29, MF17), and its proposals whose
    /// commands name one of them.
    fn history(&self, named: &[String]) -> Built {
        let review = self.sources.review;
        let findings: Vec<Value> = review
            .findings()
            .iter()
            // One its reviewer withdrew (#997) was filed by mistake: no
            // part of the node's history.
            .filter(|finding| {
                named.contains(&finding.node)
                    && !self.sources.current.contains(&finding.id)
                    && !matches!(finding.status, Status::Withdrawn { .. })
            })
            .map(|finding| {
                let mut said = json!({
                    "finding_id": finding.id,
                    "element_id": finding.node,
                    "guideline_ids": finding.guidelines,
                    "pass": review.pass_now(self.case, finding),
                    // A challenge recorded whose counter goal is gone is
                    // open again, as the user sees it (CR7).
                    "status": if finding.is_open_in(self.case.view) {
                        "open"
                    } else {
                        "resolved"
                    },
                    "problem": finding.problem,
                });
                if let Some(typed) = self.type_filed_on(finding) {
                    said["element_type"] = json!(typed);
                }
                // A challenge (CR4, CR7): its kind of doubt and how it
                // ended, only where there is one, so that a packet without
                // challenges is as it was.
                if let Value::Object(fields) = &mut said {
                    if let Some(doubt) = finding.doubt {
                        fields.insert("doubt".to_owned(), json!(doubt));
                    }
                    if let Status::Resolved {
                        outcome: Some(outcome),
                        ..
                    } = &finding.status
                    {
                        // A refuted one recorded in the case (CR8) names
                        // its counter goal too, while both are there.
                        let counter_goal = finding.counter_goal_in(self.case.view);
                        fields.insert("outcome".to_owned(), json!(outcome.word()));
                        if let Some(counter_goal) = counter_goal {
                            fields.insert("counter_goal".to_owned(), json!(counter_goal));
                        }
                    }
                    if finding.recorded_gone(self.case.view) {
                        fields.insert("counter_goal_gone".to_owned(), json!(true));
                    }
                    // An agent's live word that it no longer applies (#832,
                    // MF23), only where there is one: a later pass sees it
                    // before it cites the finding, which takes the word away.
                    if let Some(said) = finding.no_longer_applies_live(self.case.view) {
                        fields.insert(
                            "no_longer_applies".to_owned(),
                            json!({
                                "reason": said.reason,
                                "at": said.at,
                                "reviewer": said.by,
                                "client": said.client,
                            }),
                        );
                    }
                }
                said
            })
            .collect();
        let proposals: Vec<Value> = review
            .proposals()
            .iter()
            .filter(|proposal| {
                proposal.steps.iter().any(|step| {
                    step.command
                        .ids()
                        .iter()
                        .any(|id| named.iter().any(|named| named == id))
                })
            })
            .map(|proposal| {
                // Each command whole, as the core records it: what it changes,
                // the elements it names and the texts it sets.
                let commands: Vec<Value> = proposal
                    .steps
                    .iter()
                    .filter_map(|step| serde_json::to_value(&step.command).ok())
                    .collect();
                json!({
                    "proposal_id": proposal.id,
                    "status": match proposal.status {
                        crate::ProposalStatus::Open => "pending",
                        crate::ProposalStatus::Accepted { .. } => "accepted",
                        crate::ProposalStatus::Rejected { .. } => "rejected",
                    },
                    "commands": commands,
                    // What it proposed, as whoever proposed it wrote it
                    // (D7); "" where nobody said.
                    "summary": proposal.why.clone().unwrap_or_default(),
                })
            })
            .collect();
        fields([
            ("prior_findings", Value::Array(findings)),
            ("proposal_history", Value::Array(proposals)),
        ])
    }
}

/// A package to be built later, in its place.
fn placeholder(id: &str, required: bool) -> PacketPackage {
    PacketPackage {
        id: id.to_owned(),
        required,
        state: Availability::Empty,
        data: None,
        reason: None,
        omitted: BTreeMap::new(),
        when_absent: None,
    }
}

/// Every element id the packages name, the node's first.
fn named_elements(node: &str, packages: &[PacketPackage]) -> Vec<String> {
    let mut ids = vec![node.to_owned()];
    fn collect(value: &Value, ids: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(Value::String(id)) = map.get("element_id")
                    && !id.is_empty()
                    && !ids.contains(id)
                {
                    ids.push(id.clone());
                }
                map.values().for_each(|inner| collect(inner, ids));
            }
            Value::Array(items) => items.iter().for_each(|inner| collect(inner, ids)),
            _ => {}
        }
    }
    for package in packages {
        if let Some(data) = &package.data {
            data.values().for_each(|value| collect(value, &mut ids));
        }
    }
    ids
}

/// The role a report's word names. A report of another catalogue version may
/// hold any word.
fn known_role(word: &str) -> Option<Role> {
    let roles = crate::report::ROLES.iter();
    roles.copied().find(|each| each.as_str() == word)
}

/// The word a line's kind is named by, as `PARENT` names a relationship.
const fn kind_word(kind: EdgeKind) -> &'static str {
    match kind {
        EdgeKind::SupportedBy => "SupportedBy",
        EdgeKind::InContextOf => "InContextOf",
        EdgeKind::Challenge => "Challenges",
        EdgeKind::Neutral => UNKNOWN,
    }
}

/// The nodes at the ends of `line`: for one at a relationship, that it
/// leaves alone.
fn ends(line: &Edge) -> impl Iterator<Item = &str> {
    let to = (!line.to_relationship).then_some(line.to.as_str());
    std::iter::once(line.from.as_str()).chain(to)
}

/// The node `edge` puts under another, that parent, and the relationship
/// as GSN names it: the lower end of a
/// `SupportedBy` or `InContextOf` line, under its upper end; a challenge,
/// under the node it challenges.
fn hangs(edge: &Edge) -> Option<(&str, &str, &'static str)> {
    if edge.to_relationship {
        return None;
    }
    match edge.kind {
        EdgeKind::SupportedBy => Some((&edge.to, &edge.from, "SupportedBy")),
        EdgeKind::InContextOf => Some((&edge.to, &edge.from, "InContextOf")),
        EdgeKind::Challenge => Some((&edge.from, &edge.to, "Challenges")),
        EdgeKind::Neutral => None,
    }
}

/// The lines of each relationship something challenges, by its id.
type ChallengedLines<'a> = HashMap<&'a str, Vec<&'a Edge>>;

/// Of those a challenge line reaches, and of `also`.
fn challenged_lines<'a, 'b>(
    view: &'a View,
    also: impl Iterator<Item = &'b str>,
) -> ChallengedLines<'a> {
    let mut lines: ChallengedLines<'a> = (view.edges.iter())
        .filter(|edge| edge.kind == EdgeKind::Challenge && edge.to_relationship)
        .map(|edge| (edge.to.as_str(), Vec::new()))
        .collect();
    let also: HashSet<&str> = also.collect();
    if !lines.is_empty() || !also.is_empty() {
        for edge in &view.edges {
            let id = edge.relationship.as_str();
            if let Some(of) = lines.get_mut(id) {
                of.push(edge);
            } else if also.contains(id) {
                lines.insert(id, vec![edge]);
            }
        }
    }
    lines
}

/// For a challenge of a relationship, the challenger with each node a line
/// of the relationship leaves, through which its scope comes.
fn scopes<'e>(
    lines: &'e ChallengedLines<'_>,
    edge: &'e Edge,
) -> impl Iterator<Item = (&'e str, &'e str)> {
    (edge.kind == EdgeKind::Challenge && edge.to_relationship)
        .then(|| lines.get(edge.to.as_str()))
        .flatten()
        .into_iter()
        .flatten()
        .map(|line| (edge.from.as_str(), line.from.as_str()))
}

/// `found` in argument order: the order of the view's nodes, which is the
/// case's own, so the same case always gives the same list.
fn in_argument_order(
    view: &View,
    mut found: Vec<(String, &'static str)>,
) -> Vec<(String, &'static str)> {
    found.sort_by_key(|(id, _)| {
        view.nodes
            .iter()
            .position(|node| node.id == *id)
            .unwrap_or(usize::MAX)
    });
    found
}

/// Node indices are argument order. Edges point in the traversal direction.
#[derive(Clone)]
struct Routes<'a> {
    index: HashMap<&'a str, usize>,
    links: Vec<Vec<usize>>,
}

struct Walk {
    depth: Vec<usize>,
    via: Vec<BTreeSet<usize>>,
    kept: BTreeSet<usize>,
}

impl Walk {
    fn ordered(&self) -> Vec<usize> {
        let mut ids: Vec<_> = self.kept.iter().copied().collect();
        ids.sort_by_key(|&i| (self.depth[i], i));
        ids
    }
}

impl<'a> Routes<'a> {
    fn new(view: &'a View) -> Self {
        Self {
            index: view
                .nodes
                .iter()
                .enumerate()
                .map(|(i, node)| (node.id.as_str(), i))
                .collect(),
            links: vec![vec![]; view.nodes.len()],
        }
    }

    fn link(&mut self, from: &str, to: &str) {
        if let (Some(&a), Some(&b)) = (self.index.get(from), self.index.get(to))
            && a != b
        {
            self.links[a].push(b);
        }
    }

    /// Breadth first for minimum distances, then back from every terminal
    /// along all incoming links. Shared branches and cycles need no recursion.
    /// What leads to a `terminal` is kept; nothing is followed past a `last`.
    fn walk(
        &self,
        start: usize,
        terminal: impl Fn(usize) -> bool,
        last: impl Fn(usize) -> bool,
        eligible: impl Fn(usize) -> bool,
    ) -> Walk {
        let mut depth = vec![usize::MAX; self.links.len()];
        let mut via = vec![BTreeSet::new(); self.links.len()];
        let mut queue = VecDeque::from([start]);
        let mut ends = vec![];
        depth[start] = 0;
        while let Some(i) = queue.pop_front() {
            if terminal(i) {
                ends.push(i);
            }
            if last(i) {
                continue;
            }
            for &j in &self.links[i] {
                if !eligible(j) {
                    continue;
                }
                via[j].insert(i);
                if depth[j] == usize::MAX {
                    depth[j] = depth[i] + 1;
                    queue.push_back(j);
                }
            }
        }
        let mut kept = BTreeSet::new();
        while let Some(i) = ends.pop() {
            if kept.insert(i) {
                ends.extend(via[i].iter().copied());
            }
        }
        Walk { depth, via, kept }
    }
}

/// Whether the view's nodes are in more than one module: a case with
/// modules, whose `PARENT` names each parent's.
fn modular(view: &View) -> bool {
    let mut modules = view.nodes.iter().filter_map(|node| node.module.as_deref());
    modules
        .next()
        .is_some_and(|first| modules.any(|other| other != first))
}

/// A node's text as the view draws it: its statement, or its name when it
/// has no statement.
fn text(node: &Node) -> String {
    node.statement
        .clone()
        .or_else(|| node.name.clone())
        .unwrap_or_default()
}

/// A node's name where [`text`] is not it: beside a statement, and saying
/// more than its identifier.
fn own_name(node: &Node) -> Option<&str> {
    let name = node.name.as_deref()?;
    node.statement.as_deref()?;
    (!name.trim().is_empty() && name != node.identifier && name != text(node)).then_some(name)
}

fn fields<const N: usize>(pairs: [(&str, Value); N]) -> Built {
    Built::Fields(
        pairs
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

fn no_carrier(id: &str) -> Built {
    Built::Not(Reason {
        code: NO_CARRIER,
        arguments: vec![id.to_owned()],
    })
}

/// SCCG: populated is not null, "", [] or {}.
fn populated(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Bool(_) | Value::Number(_) => true,
    }
}

/// Each pre-check run on the profile's selected element (PK4): not run when
/// a package it expects is not implemented, or when `af-sccg` does not
/// implement the pre-check itself ([`af_sccg::prechecks::IMPLEMENTED`]), so
/// a check that never ran is never reported clear. A check runs on the
/// whole case, a package cut at its `max_items` or not.
fn precheck_results(
    catalogue: &Catalogue,
    profile: &Profile,
    built: &[PacketPackage],
    candidates: &[Candidate],
    node: &Node,
) -> Vec<PrecheckResult> {
    let selected: Vec<&str> = profile
        .required_data
        .iter()
        .map(String::as_str)
        .filter(|id| {
            catalogue
                .data_package(id)
                .is_some_and(|package| package.role == "selected_element")
        })
        .collect();
    catalogue
        .prechecks
        .iter()
        .filter(|precheck| {
            precheck
                .expected_data
                .iter()
                .any(|id| selected.contains(&id.as_str()))
        })
        .map(|precheck| {
            let implemented = af_sccg::prechecks::IMPLEMENTED.contains(&precheck.id.as_str());
            let runnable = implemented
                && precheck.expected_data.iter().all(|id| {
                    built
                        .iter()
                        .find(|package| package.id == *id)
                        .is_some_and(|package| package.state != Availability::NotImplemented)
                });
            let fired = candidates
                .iter()
                .find(|candidate| candidate.check == precheck.id && candidate.element == node.id);
            let (result, missing_fields) = match (runnable, fired) {
                (false, _) => (PrecheckOutcome::NotRun, Vec::new()),
                (true, Some(candidate)) => (
                    PrecheckOutcome::Candidate,
                    candidate
                        .missing
                        .iter()
                        .map(|field| (*field).to_owned())
                        .collect(),
                ),
                (true, None) => (PrecheckOutcome::Clear, Vec::new()),
            };
            PrecheckResult {
                precheck_id: precheck.id.clone(),
                display_name: precheck.display_name.clone(),
                related_guideline_ids: precheck.related_guideline_ids.clone(),
                result_type: precheck.result_type.clone(),
                interpretation: precheck.interpretation.clone(),
                result,
                missing_fields,
            }
        })
        .collect()
}
