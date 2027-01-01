//! The SCCG element role of a node of the GSN view, and its review profile
//! (SG3). The role is SCCG's table, read from what the view says a node is.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{EdgeKind, Node, NodeKind, View};

use crate::catalogue::{Catalogue, Profile};

/// SCCG's notation-neutral element roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Claim,
    Strategy,
    Evidence,
    Context,
    Assumption,
    Justification,
    Challenge,
}

impl Role {
    /// Every role.
    pub const ALL: [Self; 7] = [
        Self::Claim,
        Self::Strategy,
        Self::Evidence,
        Self::Context,
        Self::Assumption,
        Self::Justification,
        Self::Challenge,
    ];

    /// As the catalogue writes it (`element_role`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claim => "claim",
            Self::Strategy => "strategy",
            Self::Evidence => "evidence",
            Self::Context => "context",
            Self::Assumption => "assumption",
            Self::Justification => "justification",
            Self::Challenge => "challenge",
        }
    }
}

/// The role of `node`, a node of `view` (SG3): a Goal is a claim, or a
/// challenge when a challenge line leaves it (a counter goal); a Solution is
/// evidence, counter evidence too; each other kind is its own. An
/// undeveloped node keeps its role, as does one to be supported by contract
/// (R29). A neutral node, a node of another
/// package drawn in this one, and an away element, have none here: an away
/// element repeats one of another module, which is reviewed where it
/// belongs, so it has no role, profile, packet or pre-check (modular plan
/// MX20). A typed away Solution with an unavailable target is reviewed
/// locally for its uses (SCCG 0.14.0). A module or contract reference has none for the same reason: it
/// stands for the whole argument of a module reviewed where it is (M8).
/// An ACP's description (R17), which the view holds apart from its nodes,
/// is a justification: a confidence argument written as text (SCCG 0.12's
/// `GSN Confidence Argument`; D4 of the SCCG 0.12 plan).
pub fn role(view: &View, node: &Node) -> Option<Role> {
    if described(view, &node.id) {
        return Some(Role::Justification);
    }
    if unresolved_solution(view, node) {
        return Some(Role::Evidence);
    }
    role_by(node, |id| {
        view.edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == id)
    })
}

/// The role of each node of `view` that has one, by id: [`role`] of every
/// node and ACP's description, reading the view's lines once, for a whole
/// case at a time.
pub fn roles(view: &View) -> HashMap<&str, Role> {
    let challenging: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.as_str())
        .collect();
    view.nodes
        .iter()
        .filter_map(|node| {
            let role = if unresolved_solution(view, node) {
                Some(Role::Evidence)
            } else {
                role_by(node, |id| challenging.contains(id))
            };
            role.map(|role| (node.id.as_str(), role))
        })
        .chain(
            view.descriptions
                .iter()
                .map(|node| (node.id.as_str(), Role::Justification)),
        )
        .collect()
}

/// Whether `id` is an ACP's description in `view` (R17): text that shows as
/// the ACP, not a node.
pub fn described(view: &View, id: &str) -> bool {
    view.descriptions.iter().any(|node| node.id == id)
}

// A typed away solution can still have local uses when its original
// is unavailable. Never guess the type of a neutral citation.
fn unresolved_solution(view: &View, node: &Node) -> bool {
    node.elsewhere.is_none()
        && node.kind == NodeKind::Solution
        && node
            .away
            .as_ref()
            .is_some_and(|away| !view.nodes.iter().any(|n| n.id == away.cites))
}

/// [`role`], `challenges` saying whether a challenge line leaves a node.
fn role_by(node: &Node, challenges: impl Fn(&str) -> bool) -> Option<Role> {
    if node.elsewhere.is_some() || node.away.is_some() {
        return None;
    }
    Some(match node.kind {
        NodeKind::Goal => {
            if challenges(&node.id) {
                Role::Challenge
            } else {
                Role::Claim
            }
        }
        NodeKind::Strategy => Role::Strategy,
        NodeKind::Solution => Role::Evidence,
        NodeKind::Context => Role::Context,
        NodeKind::Assumption => Role::Assumption,
        NodeKind::Justification => Role::Justification,
        NodeKind::ModuleReference
        | NodeKind::ContractReference
        | NodeKind::Choice
        | NodeKind::Neutral
        | NodeKind::Module
        | NodeKind::Contract => {
            return None;
        }
    })
}

/// The one review profile a role chooses: the profile that applies to the
/// GSN element of that role (SCCG: no choice is needed).
pub fn profile_of(catalogue: &Catalogue, role: Role) -> Option<&Profile> {
    let elements: Vec<&str> = catalogue
        .element_types
        .iter()
        .filter(|element| element.is_gsn(role))
        .map(|element| element.element.as_str())
        .collect();
    catalogue.review_profiles.iter().find(|profile| {
        profile
            .applies_to
            .iter()
            .any(|name| elements.contains(&name.as_str()))
    })
}
