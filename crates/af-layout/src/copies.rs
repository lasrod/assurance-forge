//! Shared leaves drawn under each parent (#996, decided by the maintainer on
//! 10 December 2026).
//!
//! A Solution, Context, Assumption or Justification (an away one too) with
//! nothing under it that several nodes use is drawn once under each of them,
//! with the same identifier, so no line crosses the diagram to reach it. The
//! copies are one SACM element drawn more than once: the view is not
//! changed, only what is laid out from it. Each copy is a node of the
//! diagram with the element's SACM id and, in [`DiagramNode::copy_under`],
//! the parent it is drawn under; selecting, editing and marking act on the
//! id, so on every copy at once.
//!
//! GSN allows it: an element may have several parents (GSN v3 §1:2.2.2);
//! an element repeated as an exact copy is how the standard continues an
//! argument on another diagram (§1:2.2.20); and "the same element included
//! multiple times ... does not break GSN rules provided they are indeed
//! identical, and is likely to apply more to contextual elements such as
//! assumption, justification and context" (§2:8.2.5). A line's shape says
//! nothing of what it means (§2:2.9).
//!
//! The copies are made in a view laid out in place of the shown one: each
//! copy is a node of its own there, under an id no XMI id can be (the
//! element's id, [`SEPARATOR`], the parent's), and the lines and points
//! from that parent go to it. The layout then places, routes and checks
//! them as any node; [`restore`] gives the diagram's nodes and lines their
//! SACM ids back.

use std::collections::HashMap;

use af_gsn::view::{EdgeKind, NodeKind, View};

use crate::model::{DiagramEdge, DiagramNode};

/// How an element with nothing under it that several nodes use is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SharedLeaves {
    /// Once under each node that uses it, with the same identifier: the
    /// default (#996).
    #[default]
    Copied,
    /// Once, with a line from each node that uses it, as before #996.
    Once,
}

/// Between the element's id and the parent's in a copy's id in the view
/// laid out. An XMI id is an XML name, which holds no control character.
const SEPARATOR: char = '\u{1}';

/// Whether `kind` is drawn once under each parent when it is a shared leaf:
/// the four with nothing under them in GSN (Table 1:2-1). A Goal or a
/// Strategy is drawn once, with its lines, whatever is under it: no subtree
/// is repeated.
fn copied_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Solution | NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
    )
}

/// The view laid out in place of `view`, each shared leaf a node under each
/// parent, or `None` when `view` has none. A shared leaf is a node of a
/// kind [`copied_kind`] names that
///
/// - has no line from it (nothing under it, in its context, or challenged
///   by it),
/// - is reached only by SupportedBy and InContextOf lines from nodes, so
///   nothing challenges it or cites it by a neutral line, which places what
///   it reaches beside one node, and
/// - is reached from two nodes or more.
///
/// Its copies come where it was in the order of the nodes, in the order of
/// the first line from each parent. The rest of the view is as it was.
pub(crate) fn expand(view: &View) -> Option<View> {
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    let count = view.nodes.len();
    let mut excluded = vec![false; count];
    // Each node's parents by SupportedBy or InContextOf, in edge order.
    let mut parents: Vec<Vec<&str>> = vec![Vec::new(); count];
    for edge in &view.edges {
        if let Some(&from) = index.get(edge.from.as_str()) {
            excluded[from] = true;
        }
        if edge.to_relationship {
            continue;
        }
        let Some(&to) = index.get(edge.to.as_str()) else {
            continue;
        };
        let from_node = index.contains_key(edge.from.as_str());
        match edge.kind {
            EdgeKind::SupportedBy | EdgeKind::InContextOf if from_node && edge.from != edge.to => {
                if !parents[to].contains(&edge.from.as_str()) {
                    parents[to].push(edge.from.as_str());
                }
            }
            _ => excluded[to] = true,
        }
    }
    let shared: Vec<bool> = (0..count)
        .map(|i| !excluded[i] && copied_kind(view.nodes[i].kind) && parents[i].len() > 1)
        .collect();
    if !shared.contains(&true) {
        return None;
    }
    let mut nodes = Vec::with_capacity(count);
    for (i, node) in view.nodes.iter().enumerate() {
        if !shared[i] {
            nodes.push(node.clone());
            continue;
        }
        for parent in &parents[i] {
            let mut copy = node.clone();
            copy.id = copy_id(&node.id, parent);
            nodes.push(copy);
        }
    }
    let is_shared = |id: &str| index.get(id).is_some_and(|&i| shared[i]);
    let mut edges = view.edges.clone();
    for edge in &mut edges {
        if !edge.to_relationship && is_shared(&edge.to) {
            edge.to = copy_id(&edge.to, &edge.from);
        }
    }
    let mut acps = view.acps.clone();
    for acp in &mut acps {
        if is_shared(&acp.to) {
            acp.to = copy_id(&acp.to, &acp.from);
        }
    }
    Some(View {
        nodes,
        edges,
        acps,
        unplaced: view.unplaced.clone(),
        findings: view.findings.clone(),
        descriptions: view.descriptions.clone(),
        confidence: view.confidence.clone(),
    })
}

/// The id of the copy of `id` under `parent` in the view laid out.
fn copy_id(id: &str, parent: &str) -> String {
    format!("{id}{SEPARATOR}{parent}")
}

/// The element's id of a node of the view laid out: a copy's element's,
/// else the id itself.
pub(crate) fn element(id: &str) -> &str {
    split(id).map_or(id, |(element, _)| element)
}

/// The element's id and the parent's of a copy's id; `None` for any other.
fn split(id: &str) -> Option<(&str, &str)> {
    id.split_once(SEPARATOR)
}

/// The diagram's nodes and lines with their SACM ids again: each copy's id
/// the element's, with the parent it is under in `copy_under`, and each
/// line into a copy into the element.
pub(crate) fn restore(nodes: &mut [DiagramNode], edges: &mut [DiagramEdge]) {
    for node in nodes {
        if let Some((id, parent)) = split(&node.id) {
            node.copy_under = Some(parent.to_owned());
            node.id = id.to_owned();
        }
    }
    for edge in edges {
        if let Some((id, _)) = split(&edge.to) {
            edge.to = id.to_owned();
        }
        if let Some((id, _)) = split(&edge.from) {
            edge.from = id.to_owned();
        }
    }
}
