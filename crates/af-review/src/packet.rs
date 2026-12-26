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

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, View};
use af_sccg::catalogue::{AvailabilityState, Code, DataPackage, Guideline, Profile, WhenAbsent};
use af_sccg::prechecks::{Candidate, cited, prechecks};
use af_sccg::{Catalogue, Role, role};
use af_terms::{Glossary, Matcher};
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
const HISTORY: &str = "CHANGE_HISTORY";
/// Filed from a packet: the finding's node is not the packet's (PK9).
pub const NOT_THE_PACKETS_NODE: &str = "AF-REVIEW-024";
/// Filed from a packet: a guideline is not in the pass named (PK9).
pub const NOT_IN_THE_PASS: &str = "AF-REVIEW-025";
/// Filed from a packet: the packet is of another SCCG version (PK9).
pub const ANOTHER_VERSION: &str = "AF-REVIEW-026";

/// A node's review packet (PK1). Its JSON is snake_case, as SCCG's names are.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Packet {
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
    /// The `selectable_elements` name of its role.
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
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
    };
    let acp_of = builder.acp_of();
    let built = builder.packages(profile, &acp_of);
    let candidates = prechecks(case.document, case.view, catalogue);
    let prechecks = precheck_results(catalogue, profile, &built, &candidates, at);
    Ok(Packet {
        sccg_version: catalogue.sccg_version.clone(),
        schema_version: catalogue.schema_version.clone(),
        element: Selected {
            element_id: at.id.clone(),
            identifier: at.shown_identifier(),
            element_role: node_role.as_str().to_owned(),
            element_type: builder.reviewed_type(),
            acp_of,
            defeated: at.defeated,
        },
        profile: PacketProfile {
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
    })
}

impl Packet {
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

/// SCCG 0.12's `selectable_elements` name for an ACP's description: of the
/// justification role, as `GSN Justification` is, so not found by the role.
const CONFIDENCE_ARGUMENT: &str = "GSN Confidence Argument";

/// The `selectable_elements` name of `role` in GSN.
fn element_type(case: Case<'_>, role: Role) -> Option<String> {
    case.catalogue
        .selectable_elements
        .iter()
        .find(|element| element.notation == "GSN" && element.element_role == role.as_str())
        .map(|element| element.element.clone())
}

/// The type of `node` as a package's list names it, always a string
/// (contract 4.0.0's `element`): the `selectable_elements` name of its role;
/// for a node with none, of the kind it is drawn as (a goal a challenge line
/// leaves a counter claim), which for an away element whose element the
/// case does not hold is that element's (MX3); a module or contract
/// reference, and a choice, by its GSN name, as SCCG's own conformance cases
/// name a reference; `""` for a node whose kind the file does not say (R7),
/// as `selectable_elements` names none for it.
fn gsn_type(case: Case<'_>, node: &Node) -> String {
    if let Some(found) = role(case.view, node).and_then(|found| element_type(case, found)) {
        return found;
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
        NodeKind::ModuleReference => return "GSN Module Reference".to_owned(),
        NodeKind::ContractReference => return "GSN Contract Reference".to_owned(),
        NodeKind::Choice => return "GSN Choice".to_owned(),
        NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => return String::new(),
    };
    element_type(case, drawn).unwrap_or_default()
}

/// What a package's builder gives: its fields, or why it has none.
enum Built {
    Fields(Map<String, Value>),
    Not(Reason),
}

struct Builder<'a> {
    case: Case<'a>,
    sources: Sources<'a>,
    node: &'a Node,
    role: Role,
    intent: Option<&'a str>,
}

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
        let mut named = named_elements(&self.node.id, &out);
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
        for (id, required) in later {
            let built = if id == GLOSSARY {
                self.glossary(&named)
            } else {
                self.history(&named)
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
        let (state, data, reason) = match built {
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
            "PARENT" => self.parent(),
            "CHILDREN" => self.children(),
            "DIRECT_CONTEXT" => self.direct_context(),
            "INHERITED_CONTEXT" => self.inherited_context(),
            "STRATEGY" => self.strategy(),
            "CONFIDENCE_OF" => self.confidence_of(),
            "EVIDENCE_ITEM" => self.evidence_item(),
            "EVIDENCE_PATH" => self.evidence_path(),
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
    /// element has no field for it (`selectable_elements` names no away
    /// element; SCCG issue #29), and a field under another name is not
    /// read by the review, so it is sent beside the three published ones.
    /// Both it and a module or contract reference carry `cites` (SCCG
    /// 0.12.0's `child_element` and `path_element`): the element it stands
    /// for, or the module or contract module a reference names (its
    /// argument package or binding).
    /// A defeated node, or an away element of one, is marked `defeated`
    /// the same way (DF3, DF7, DF10): the diagram draws GSN's cross on it.
    fn element(&self, node: &Node) -> Value {
        let mut element = match &node.away {
            None => json!({
                "element_id": node.id,
                "element_type": self.type_of(node),
                "text": text(node),
            }),
            Some(away) => json!({
                "element_id": node.id,
                "element_type": self.type_of(self.node(&away.cites).unwrap_or(node)),
                "text": text(node),
                "cites": away.cites,
                "away": {
                    "cites": away.cites,
                    "module": away.module,
                    "module_name": away.module_name,
                },
            }),
        };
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

    fn type_of(&self, node: &Node) -> Value {
        Value::String(gsn_type(self.case, node))
    }

    fn selected(&self, definition: Option<&DataPackage>) -> Built {
        let mut map = Map::new();
        map.insert("element_id".to_owned(), json!(self.node.id));
        map.insert("element_type".to_owned(), json!(self.reviewed_type()));
        map.insert("text".to_owned(), json!(text(self.node)));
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
    /// is what it challenges. Empty at the top, and at the top of a
    /// confidence argument, which `CONFIDENCE_OF` ties to the case.
    fn parent(&self) -> Built {
        let view = self.case.view;
        let modular = modular(view);
        let found = in_argument_order(view, parents(view, &self.node.id));
        // A parent the view draws no node for is not dropped: the list
        // would claim fewer parents than the case has (PK2).
        if found.iter().any(|(id, _)| self.node(id).is_none()) {
            return no_carrier("PARENT");
        }
        let elements: Vec<Value> = found
            .into_iter()
            .filter_map(|(id, kind)| {
                let parent = self.node(&id)?;
                let mut element = self.element(parent);
                if let Some(map) = element.as_object_mut() {
                    map.insert("relationship_type".to_owned(), json!(kind));
                    if modular && let Some(module) = &parent.module {
                        map.insert("module".to_owned(), json!(module));
                    }
                    if lines_to_parent_defeated(view, &self.node.id, &id) {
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
        self.context_in(
            self.case.view.edges.iter().filter(|edge| {
                edge.kind == EdgeKind::InContextOf && edge.from == of && !edge.to_relationship
            }),
            |id| self.node(id),
        )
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
    /// an ancestor it is attached to, in `PARENT`'s order. At the top of a
    /// confidence argument, where the claim has no parent, each assurance
    /// claim point's `from` end stands in for a parent, in
    /// `CONFIDENCE_OF`'s order; so it does for a confidence claim above the
    /// node (SCCG 0.12.0). Each ancestor is visited once from each parent,
    /// so a cycle ends the walk, and the node is never its own ancestor.
    /// Each item is listed once, nearest first, then in argument order.
    fn inherited_context(&self) -> Built {
        let view = self.case.view;
        let up = in_argument_order(view, parents(view, &self.node.id));
        let starts: Vec<String> = if up.is_empty() {
            let mut froms: Vec<String> = Vec::new();
            for acp in self.acp_of() {
                if let Some(from) = acp.from["element_id"].as_str()
                    && !froms.iter().any(|had| had == from)
                {
                    froms.push(from.to_owned());
                }
            }
            froms
        } else {
            up.into_iter().map(|(id, _)| id).collect()
        };
        // The case read once, so the walk costs no more than its reach on a
        // large case: each node by id with its place in argument order,
        // what each hangs from, and the InContextOf lines leaving each.
        // The first node of an id, as `Case::node` finds it.
        let mut nodes: HashMap<&str, (usize, &Node)> = HashMap::new();
        for (at, node) in view.nodes.iter().enumerate() {
            nodes.entry(node.id.as_str()).or_insert((at, node));
        }
        let mut hangs_from: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut context_lines: HashMap<&str, Vec<&Edge>> = HashMap::new();
        for edge in &view.edges {
            if let Some((node, parent, _)) = hangs(view, edge) {
                let list = hangs_from.entry(node).or_default();
                if !list.contains(&parent) {
                    list.push(parent);
                }
            }
            if edge.kind == EdgeKind::InContextOf && !edge.to_relationship {
                context_lines
                    .entry(edge.from.as_str())
                    .or_default()
                    .push(edge);
            }
        }
        // What an ancestor hangs from: its parents, or, for a confidence
        // claim with none, its claim points' `from` ends, so everything
        // below a confidence argument reads the scope of what it is about
        // (SCCG 0.12.0).
        let mut froms: HashMap<String, Vec<String>> = HashMap::new();
        let mut ups = |at: &str| -> Vec<String> {
            match hangs_from.get(at) {
                Some(found) => found.iter().map(|id| (*id).to_owned()).collect(),
                None => froms
                    .entry(at.to_owned())
                    .or_insert_with(|| self.acp_froms(at))
                    .clone(),
            }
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
            parents(view, &self.node.id)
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
                    lines_to_parent_defeated(view, &self.node.id, &strategy.id)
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

    /// The nodes on the support paths from the node down to Solutions, and
    /// the Solutions reached (V16, V27), each list nearest first by the
    /// fewest links down, then in argument order (SCCG 0.12.0), so a cut at
    /// `max_items` keeps the nearest. At an away goal the path goes on from the goal it cites, in
    /// its own module, as EV.1's trace does (V16): the away goal, then the
    /// goal cited and what is below it. At a module reference it goes on
    /// from the goals it stands for (`referenced_goals`; decided by the user
    /// on 6 December 2026), and at a contract reference from its contract
    /// module's top goals, the away goals no node of it supports, on
    /// through the goals their away goals cite (decided by the user on 6
    /// December 2026, with the contracts plan's K2).
    fn evidence_path(&self) -> Built {
        let view = self.case.view;
        let document = self.case.document;
        let mut path: Vec<&str> = Vec::new();
        let mut evidence: Vec<&str> = Vec::new();
        let mut visited: HashSet<&str> = HashSet::from([self.node.id.as_str()]);
        let mut reaching: HashSet<&str> = HashSet::new();
        // Whether a Solution is reached below `at`, recording the way. A node
        // met again counts only once it is known to reach one: a node still
        // being walked, on a cycle, is not known to.
        fn walk<'v>(
            document: &sacm::model::Document,
            view: &'v View,
            at: &'v str,
            visited: &mut HashSet<&'v str>,
            reaching: &mut HashSet<&'v str>,
            path: &mut Vec<&'v str>,
            evidence: &mut Vec<&'v str>,
        ) -> bool {
            let mut reached = false;
            // A defeated line supports nothing (DF4): the path does not go
            // through it, as EV.1's trace does not.
            for edge in view.edges.iter().filter(|edge| {
                edge.kind == EdgeKind::SupportedBy && edge.from == at && !edge.defeated
            }) {
                let Some(child) = view.nodes.iter().find(|node| node.id == edge.to) else {
                    continue;
                };
                if child.kind == NodeKind::Solution {
                    if !evidence.contains(&child.id.as_str()) {
                        evidence.push(child.id.as_str());
                    }
                    reached = true;
                    continue;
                }
                if !visited.insert(child.id.as_str()) {
                    reached |= reaching.contains(child.id.as_str());
                    continue;
                }
                let at_path = path.len();
                path.push(child.id.as_str());
                let below = match &child.away {
                    Some(_) if child.kind == NodeKind::Goal => {
                        cited_and_below(document, view, child, visited, reaching, path, evidence)
                    }
                    // On from each goal the module or contract reference
                    // stands for, each once.
                    None if child.kind.is_reference() => {
                        let mut found = false;
                        let names = child
                            .reference
                            .as_ref()
                            .map(|reference| reference.names.as_str());
                        for goal in names
                            .map(|module| af_gsn::view::referenced_goals(document, view, module))
                            .unwrap_or_default()
                        {
                            if !visited.insert(goal) {
                                found |= reaching.contains(goal);
                                continue;
                            }
                            let at_goal = path.len();
                            path.push(goal);
                            let below = match view.nodes.iter().find(|node| node.id == goal) {
                                // A contract module's top away goal.
                                Some(node) if node.away.is_some() => cited_and_below(
                                    document, view, node, visited, reaching, path, evidence,
                                ),
                                _ => walk(document, view, goal, visited, reaching, path, evidence),
                            };
                            if below {
                                reaching.insert(goal);
                                found = true;
                            } else {
                                path.truncate(at_goal);
                            }
                        }
                        found
                    }
                    _ => walk(
                        document,
                        view,
                        child.id.as_str(),
                        visited,
                        reaching,
                        path,
                        evidence,
                    ),
                };
                if below {
                    reaching.insert(child.id.as_str());
                    reached = true;
                } else {
                    path.truncate(at_path);
                }
            }
            reached
        }
        // An away goal (V16): on from the goal it cites, each node once;
        // and, in a contract module, where lines from it are drawn (W72),
        // on through what supports it there too, as EV.1 counts both.
        fn cited_and_below<'v>(
            document: &sacm::model::Document,
            view: &'v View,
            away_goal: &'v Node,
            visited: &mut HashSet<&'v str>,
            reaching: &mut HashSet<&'v str>,
            path: &mut Vec<&'v str>,
            evidence: &mut Vec<&'v str>,
        ) -> bool {
            let mut found = false;
            let cites = away_goal.away.as_ref().map(|away| away.cites.as_str());
            match cites.and_then(|cites| view.nodes.iter().find(|node| node.id == cites)) {
                Some(cited) if visited.insert(cited.id.as_str()) => {
                    let at_cited = path.len();
                    path.push(cited.id.as_str());
                    if walk(
                        document,
                        view,
                        cited.id.as_str(),
                        visited,
                        reaching,
                        path,
                        evidence,
                    ) {
                        reaching.insert(cited.id.as_str());
                        found = true;
                    } else {
                        path.truncate(at_cited);
                    }
                }
                Some(cited) => found |= reaching.contains(cited.id.as_str()),
                None => {}
            }
            found |= walk(
                document,
                view,
                away_goal.id.as_str(),
                visited,
                reaching,
                path,
                evidence,
            );
            found
        }
        walk(
            document,
            view,
            self.node.id.as_str(),
            &mut visited,
            &mut reaching,
            &mut path,
            &mut evidence,
        );
        // On a cycle the walk meets a node still being walked, not yet
        // known to reach evidence, and drops the way back to it. Every node
        // walked that reaches evidence by any way down is on the path (SCCG
        // 0.12.1, `scale-cycles-50`): the selected node does when anything
        // was found, and so does each node one of whose steps down reaches
        // a node that does.
        if !evidence.is_empty() {
            reaching.insert(self.node.id.as_str());
        }
        let mut above: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for edge in view.edges.iter().filter(|edge| {
            edge.kind == EdgeKind::SupportedBy
                && !edge.defeated
                && visited.contains(edge.from.as_str())
        }) {
            above
                .entry(edge.to.as_str())
                .or_default()
                .push(edge.from.as_str());
        }
        for node in view
            .nodes
            .iter()
            .filter(|node| visited.contains(node.id.as_str()))
        {
            match &node.away {
                Some(away) if node.kind == NodeKind::Goal => {
                    above
                        .entry(away.cites.as_str())
                        .or_default()
                        .push(node.id.as_str());
                }
                None if node.kind.is_reference() => {
                    let names = node
                        .reference
                        .as_ref()
                        .map(|reference| reference.names.as_str());
                    for goal in names
                        .map(|module| af_gsn::view::referenced_goals(document, view, module))
                        .unwrap_or_default()
                    {
                        above.entry(goal).or_default().push(node.id.as_str());
                    }
                }
                _ => {}
            }
        }
        let mut queue: Vec<&str> = reaching.iter().copied().collect();
        while let Some(done) = queue.pop() {
            for &at in above.get(done).into_iter().flatten() {
                if reaching.insert(at) {
                    queue.push(at);
                }
            }
        }
        let had: HashSet<&str> = path.iter().copied().collect();
        for id in visited.iter().copied() {
            if id != self.node.id && reaching.contains(id) && !had.contains(id) {
                path.push(id);
            }
        }
        // Nearest first, then in argument order (SCCG 0.12.0): the walk
        // finds them depth first.
        let depth = depths_down(document, view, self.node.id.as_str());
        let position: BTreeMap<&str, usize> = view
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect();
        let key = |id: &&str| {
            (
                depth.get(*id).copied().unwrap_or(usize::MAX),
                position.get(*id).copied().unwrap_or(usize::MAX),
            )
        };
        path.sort_by_key(key);
        evidence.sort_by_key(key);
        // Each a `path_element`: `cites` as every element has it, and the
        // module it is in where the case has modules, as PARENT names it.
        let modular = modular(view);
        let elements = |ids: &[&str]| -> Value {
            Value::Array(
                ids.iter()
                    .filter_map(|id| self.node(id))
                    .map(|node| {
                        let mut element = self.element(node);
                        if modular
                            && let Some(module) = &node.module
                            && let Some(map) = element.as_object_mut()
                        {
                            map.insert("module".to_owned(), json!(module));
                        }
                        element
                    })
                    .collect(),
            )
        };
        fields([
            ("path_elements", elements(&path)),
            ("evidence_items", elements(&evidence)),
        ])
    }

    /// Each term of the glossary the packet's texts use, in the glossary's
    /// order (L1 to L4).
    fn glossary(&self, named: &[String]) -> Built {
        let matcher = Matcher::new(self.sources.glossary);
        let used: BTreeSet<String> = named
            .iter()
            .filter_map(|id| self.node(id))
            .flat_map(|node| matcher.find(&text(node)))
            .map(|occurrence| occurrence.term.to_string())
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
                    "pass": finding.pass,
                    // A challenge recorded whose counter goal is gone is
                    // open again, as the user sees it (CR7).
                    "status": if finding.is_open_in(self.case.view) {
                        "open"
                    } else {
                        "resolved"
                    },
                    "problem": finding.problem,
                });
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
                        let how = match outcome {
                            crate::Outcome::Fixed => "fixed",
                            crate::Outcome::Refuted { .. } => "refuted",
                            crate::Outcome::Recorded { .. } => "recorded",
                        };
                        let counter_goal = finding.counter_goal_in(self.case.view);
                        fields.insert("outcome".to_owned(), json!(how));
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

/// The nodes `node` hangs from, each with the relationship as GSN names
/// it: a node whose `SupportedBy` or `InContextOf` line reaches it, and what
/// it challenges (for a line, the node the line leaves).
fn parents(view: &View, node: &str) -> Vec<(String, &'static str)> {
    let mut found: Vec<(String, &'static str)> = Vec::new();
    for (below, parent, kind) in view.edges.iter().filter_map(|edge| hangs(view, edge)) {
        if below == node && !found.iter().any(|(each, _)| each == parent) {
            found.push((parent.to_owned(), kind));
        }
    }
    found
}

/// The node `edge` puts under another, that parent, and the relationship
/// as GSN names it, as [`parents`] reads them: the lower end of a
/// `SupportedBy` or `InContextOf` line, under its upper end; a challenge,
/// under what it challenges (for a line, the node the line leaves).
fn hangs<'v>(view: &'v View, edge: &'v Edge) -> Option<(&'v str, &'v str, &'static str)> {
    match edge.kind {
        EdgeKind::SupportedBy if !edge.to_relationship => {
            Some((&edge.to, &edge.from, "SupportedBy"))
        }
        EdgeKind::InContextOf if !edge.to_relationship => {
            Some((&edge.to, &edge.from, "InContextOf"))
        }
        EdgeKind::Challenge if edge.to_relationship => first_edge(view, &edge.to)
            .map(|line| (edge.from.as_str(), line.from.as_str(), "Challenges")),
        EdgeKind::Challenge => Some((&edge.from, &edge.to, "Challenges")),
        _ => None,
    }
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

/// The fewest links down from `from` to each node `EVIDENCE_PATH`'s walk
/// reaches, by the walk's own steps: a support line that is not defeated,
/// an away goal on to the goal it cites, and a module or contract
/// reference on to the goals it stands for.
fn depths_down<'v>(
    document: &sacm::model::Document,
    view: &'v View,
    from: &'v str,
) -> BTreeMap<&'v str, usize> {
    let mut depth: BTreeMap<&'v str, usize> = BTreeMap::from([(from, 0)]);
    let mut frontier: Vec<&'v str> = vec![from];
    let mut level = 0;
    while !frontier.is_empty() {
        level += 1;
        let mut following: Vec<&'v str> = Vec::new();
        for at in frontier {
            let mut below: Vec<&'v str> = view
                .edges
                .iter()
                .filter(|edge| {
                    edge.kind == EdgeKind::SupportedBy && edge.from == at && !edge.defeated
                })
                .map(|edge| edge.to.as_str())
                .collect();
            if at != from
                && let Some(node) = view.nodes.iter().find(|node| node.id == at)
            {
                if let Some(away) = &node.away
                    && node.kind == NodeKind::Goal
                {
                    below.push(away.cites.as_str());
                }
                if node.kind.is_reference()
                    && let Some(reference) = &node.reference
                {
                    below.extend(af_gsn::view::referenced_goals(
                        document,
                        view,
                        &reference.names,
                    ));
                }
            }
            for each in below {
                if !depth.contains_key(each) {
                    depth.insert(each, level);
                    following.push(each);
                }
            }
        }
        frontier = following;
    }
    depth
}

/// Whether the view's nodes are in more than one module: a case with
/// modules, whose `PARENT` names each parent's.
fn modular(view: &View) -> bool {
    let mut modules = view.nodes.iter().filter_map(|node| node.module.as_deref());
    modules
        .next()
        .is_some_and(|first| modules.any(|other| other != first))
}

/// Whether every line that puts `node` under `parent` is defeated, as
/// `parents` reads the lines (DF4).
fn lines_to_parent_defeated(view: &View, node: &str, parent: &str) -> bool {
    let lines: Vec<&Edge> = view
        .edges
        .iter()
        .filter(|edge| match edge.kind {
            EdgeKind::SupportedBy | EdgeKind::InContextOf => {
                edge.to == node && edge.from == parent && !edge.to_relationship
            }
            EdgeKind::Challenge if edge.from == node => {
                if edge.to_relationship {
                    first_edge(view, &edge.to).is_some_and(|line| line.from == parent)
                } else {
                    edge.to == parent
                }
            }
            _ => false,
        })
        .collect();
    !lines.is_empty() && lines.iter().all(|edge| edge.defeated)
}

fn first_edge<'v>(view: &'v View, relationship: &str) -> Option<&'v Edge> {
    view.edges
        .iter()
        .find(|edge| edge.relationship == relationship)
}

/// A node's text as the view draws it: its statement, or its name when it
/// has no statement.
fn text(node: &Node) -> String {
    node.statement
        .clone()
        .or_else(|| node.name.clone())
        .unwrap_or_default()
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
