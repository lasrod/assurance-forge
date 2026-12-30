//! How each challenge of a case stands: defeated, answered by another
//! challenge that stands, or standing. Read from the view, for the Overview
//! and a node's review packet alike.

use std::collections::{HashMap, HashSet};

use crate::view::{Edge, EdgeKind, View};

/// How a challenge stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It, or its line, is defeated.
    Defeated,
    /// A challenge that stands is against it, or against its line.
    Answered,
    /// Neither, or it is one of a circle of challenges, where none is
    /// answered.
    Stands,
}

impl Standing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Defeated => "defeated",
            Self::Answered => "answered",
            Self::Stands => "stands",
        }
    }
}

/// Each challenge line of `view`, in its order, with how it stands.
pub fn challenges(view: &View) -> Vec<(&Edge, Standing)> {
    let lines: Vec<&Edge> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let defeated: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.defeated)
        .map(|node| node.id.as_str())
        .collect();
    let mut against: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, edge) in lines.iter().enumerate() {
        against.entry(edge.to.as_str()).or_default().push(at);
    }
    // From those nothing standing is against: each round settles at least
    // one, and what is left challenges in a circle.
    let mut settled: Vec<Option<Standing>> = lines
        .iter()
        .map(|edge| {
            (edge.defeated || defeated.contains(edge.from.as_str())).then_some(Standing::Defeated)
        })
        .collect();
    loop {
        let mut more = false;
        for (at, edge) in lines.iter().enumerate() {
            if settled[at].is_some() {
                continue;
            }
            let mut of = [edge.from.as_str(), edge.relationship.as_str()]
                .into_iter()
                .filter_map(|id| against.get(id))
                .flatten()
                .map(|other| settled[*other]);
            let now = if of.clone().any(|each| each == Some(Standing::Stands)) {
                Some(Standing::Answered)
            } else if of.all(|each| each.is_some()) {
                Some(Standing::Stands)
            } else {
                None
            };
            if now.is_some() {
                settled[at] = now;
                more = true;
            }
        }
        if !more {
            break;
        }
    }
    lines
        .into_iter()
        .zip(settled)
        .map(|(edge, standing)| (edge, standing.unwrap_or(Standing::Stands)))
        .collect()
}
