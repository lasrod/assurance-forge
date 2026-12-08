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
/// MX20). A module or contract reference has none for the same reason: it
/// stands for the whole argument of a module reviewed where it is (M8).
pub fn role(view: &View, node: &Node) -> Option<Role> {
    role_by(node, |id| {
        view.edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == id)
    })
}

/// The role of each node of `view` that has one, by id: [`role`] of every
/// node, reading the view's lines once, for a whole case at a time.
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
            role_by(node, |id| challenging.contains(id)).map(|role| (node.id.as_str(), role))
        })
        .collect()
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
        .selectable_elements
        .iter()
        .filter(|element| element.notation == "GSN" && element.element_role == role.as_str())
        .map(|element| element.element.as_str())
        .collect();
    catalogue.review_profiles.iter().find(|profile| {
        profile
            .applies_to
            .iter()
            .any(|name| elements.contains(&name.as_str()))
    })
}
