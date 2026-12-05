//! The split of a diagram into fragments, a file each, joined by GSN's
//! off-diagram decorator (§1:2.2.20; DX7 to DX10 of
//! `docs/roadmap/diagram-export.md`).
//!
//! The user picks the nodes where the argument continues in a diagram of
//! its own: goals and strategies that another node supports (DX7). Each
//! fragment holds its cut node and what is under it down to the next cut;
//! the first holds the top of the argument. What is under a node is the
//! tree the diagram is laid out from (`af_layout::outline`), so a fragment
//! holds what the whole diagram draws below and beside its cut node:
//!
//! - a context, assumption or justification goes with its node, and a
//!   challenge with what it challenges: a challenge of a relationship with
//!   the node that relationship leaves (DX10);
//! - a node with a second parent in another fragment is drawn whole where
//!   its first parent is, and repeated under the other parent (DX10);
//! - the node at the bottom of a fragment whose argument continues in
//!   another, the cut node or a second parent's child, is a copy with the
//!   decorator pointing down, naming the fragment it continues in; the cut
//!   node at the top of its own fragment has it pointing up, naming the
//!   fragments it comes from (DX9).
//!
//! Each node is drawn whole in exactly one fragment, its home; any other
//! fragment that draws it draws a copy, as the standard repeats the element
//! at a cut. A copy has no lines of its own: what it supports and its
//! context are drawn in its home. Nothing is stored: the split is made at
//! each export from the cuts the interface keeps (DX8, #454).

use std::collections::{BTreeSet, HashMap, HashSet};

use af_gsn::view::{EdgeKind, NodeKind, View};

/// One fragment of a split: a file of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Fragment {
    /// The node cut at, at its top; `None` for the first fragment, which
    /// holds the top of the argument.
    pub cut: Option<String>,
    /// What the fragment draws: the nodes, in the view's order, and the
    /// lines between them that it draws.
    pub view: View,
    /// The nodes it draws as copies of a node whose home is another
    /// fragment, by SACM id.
    pub copies: Vec<String>,
    /// The off-diagram decorators it draws.
    pub marks: Vec<Mark>,
}

/// An off-diagram decorator on a node of a fragment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The node's SACM id.
    pub node: String,
    /// It points up: the cut node at the top of its fragment, naming the
    /// fragments it comes from. Else it points down: a copy whose argument
    /// continues in the fragment it names.
    pub up: bool,
    /// The fragments it names, by their place in the split.
    pub fragments: Vec<usize>,
}

/// Why a split was not made: a node asked to be cut at is not one the
/// argument can continue from (AF-EXPORT-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotACut(pub String);

/// Whether the diagram may be cut at `node`: a goal or a strategy, not an
/// away element, that another node of `view` supports and that is not
/// where the diagram's tree starts (DX7: the argument continues there in a
/// diagram of its own). The interface offers these.
pub fn can_cut(view: &View, node: &str) -> bool {
    let Some(found) = view.nodes.iter().find(|each| each.id == node) else {
        return false;
    };
    if !matches!(found.kind, NodeKind::Goal | NodeKind::Strategy) || found.away.is_some() {
        return false;
    }
    let present: HashSet<&str> = view.nodes.iter().map(|each| each.id.as_str()).collect();
    let supported = view.edges.iter().any(|edge| {
        edge.kind == EdgeKind::SupportedBy
            && !edge.to_relationship
            && edge.to == node
            && edge.from != node
            && present.contains(edge.from.as_str())
    });
    supported
        && af_layout::outline(view)
            .iter()
            .any(|row| !row.reference && row.level > 1 && view.nodes[row.node].id == node)
}

/// `view` split at `cuts`, in their order: the first fragment, then one
/// for each cut, numbered so.
///
/// # Errors
///
/// [`NotACut`] for the first node of `cuts` the diagram cannot be cut at
/// ([`can_cut`]), or that is in `cuts` twice.
pub fn split(view: &View, cuts: &[&str]) -> Result<Vec<Fragment>, NotACut> {
    let mut seen = HashSet::new();
    for cut in cuts {
        if !seen.insert(*cut) || !can_cut(view, cut) {
            return Err(NotACut((*cut).to_owned()));
        }
    }
    let count = view.nodes.len();
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    let cut_of: HashMap<usize, usize> = cuts
        .iter()
        .enumerate()
        .filter_map(|(place, id)| Some((*index.get(id)?, place + 1)))
        .collect();

    // Each node's parent in the tree the diagram is laid out from: the
    // nearest row above it a level up, for the row that is not a reference.
    let mut parent: Vec<Option<usize>> = vec![None; count];
    let mut path: Vec<(usize, usize)> = Vec::new();
    for row in af_layout::outline(view) {
        while path.last().is_some_and(|&(_, level)| level >= row.level) {
            path.pop();
        }
        if row.reference {
            continue;
        }
        parent[row.node] = path.last().map(|&(node, _)| node);
        path.push((row.node, row.level));
    }
    // A challenge of a relationship sits beside the line into the node the
    // relationship reaches, so the tree hangs it there; it goes with the
    // node the relationship leaves, in whose fragment the line is drawn.
    let mut belongs = parent.clone();
    for edge in &view.edges {
        if edge.kind != EdgeKind::Challenge || !edge.to_relationship {
            continue;
        }
        let Some(&challenger) = index.get(edge.from.as_str()) else {
            continue;
        };
        let challenged = view
            .edges
            .iter()
            .filter(|each| each.relationship == edge.to && !each.to_relationship)
            .find(|each| index.get(each.to.as_str()).copied() == parent[challenger]);
        if let Some(&from) = challenged.and_then(|each| index.get(each.from.as_str())) {
            belongs[challenger] = Some(from);
        }
    }

    // Each node's home: the fragment of the cut it is under, else the first.
    let mut home: Vec<Option<usize>> = vec![None; count];
    for start in 0..count {
        let mut chain = Vec::new();
        let mut at = start;
        let found = loop {
            if let Some(fragment) = home[at] {
                break fragment;
            }
            if let Some(&fragment) = cut_of.get(&at) {
                break fragment;
            }
            chain.push(at);
            match belongs[at] {
                // A loop of challenges: the first fragment.
                Some(next) if !chain.contains(&next) => at = next,
                _ => break 0,
            }
        };
        if cut_of.contains_key(&at) {
            home[at] = Some(found);
        }
        for node in chain {
            home[node] = Some(found);
        }
    }
    let home: Vec<usize> = home.into_iter().map(|each| each.unwrap_or(0)).collect();

    let ends = |edge: &af_gsn::view::Edge| -> Option<(usize, Option<usize>)> {
        let from = *index.get(edge.from.as_str())?;
        if edge.to_relationship {
            return Some((from, None));
        }
        Some((from, Some(*index.get(edge.to.as_str())?)))
    };

    let mut fragments = Vec::with_capacity(cuts.len() + 1);
    for fragment in 0..=cuts.len() {
        let mut drawn: BTreeSet<usize> = (0..count).filter(|&n| home[n] == fragment).collect();
        let mut copies: BTreeSet<usize> = BTreeSet::new();
        // A copy's down mark, and the fragment it names.
        let mut down: Vec<usize> = Vec::new();
        for edge in &view.edges {
            let Some((from, Some(to))) = ends(edge) else {
                continue;
            };
            if home[from] != fragment || home[to] == fragment {
                continue;
            }
            copies.insert(to);
            if edge.kind == EdgeKind::SupportedBy && !down.contains(&to) {
                down.push(to);
            }
        }
        drawn.extend(&copies);
        let edges: Vec<af_gsn::view::Edge> = view
            .edges
            .iter()
            .filter(|edge| {
                ends(edge).is_some_and(|(from, to)| {
                    home[from] == fragment && to.is_none_or(|to| drawn.contains(&to))
                })
            })
            .cloned()
            .collect();
        let relationships: HashSet<&str> = edges
            .iter()
            .map(|edge| edge.relationship.as_str())
            .collect();
        let mut marks: Vec<Mark> = down
            .iter()
            .map(|&node| Mark {
                node: view.nodes[node].id.clone(),
                up: false,
                fragments: vec![home[node]],
            })
            .collect();
        let cut = (fragment > 0).then(|| cuts[fragment - 1].to_owned());
        if let Some(cut) = &cut {
            // The fragments it is repeated in: its tree parent's first.
            let node = index[cut.as_str()];
            let mut from: Vec<usize> = parent[node].map(|p| home[p]).into_iter().collect();
            for edge in &view.edges {
                if edge.kind != EdgeKind::SupportedBy {
                    continue;
                }
                let Some((p, Some(to))) = ends(edge) else {
                    continue;
                };
                if to == node && home[p] != fragment && !from.contains(&home[p]) {
                    from.push(home[p]);
                }
            }
            marks.insert(
                0,
                Mark {
                    node: cut.clone(),
                    up: true,
                    fragments: from,
                },
            );
        }
        fragments.push(Fragment {
            cut,
            view: View {
                nodes: drawn.iter().map(|&n| view.nodes[n].clone()).collect(),
                acps: view
                    .acps
                    .iter()
                    .filter(|acp| relationships.contains(acp.relationship.as_str()))
                    .cloned()
                    .collect(),
                descriptions: view.descriptions.clone(),
                edges,
                unplaced: Vec::new(),
                findings: Vec::new(),
            },
            copies: copies.iter().map(|&n| view.nodes[n].id.clone()).collect(),
            marks,
        });
    }
    Ok(fragments)
}
