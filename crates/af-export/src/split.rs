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
/// argument can continue from (AF-EXPORT-009).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotACut(pub String);

/// Whether the diagram may be cut at `node`: a goal or a strategy, not an
/// away element, that another node of `view` supports and that is not
/// where the diagram's tree starts (DX7: the argument continues there in a
/// diagram of its own). The interface offers these.
pub fn can_cut(view: &View, node: &str) -> bool {
    cuttable(view, &af_layout::outline(view))
        .iter()
        .any(|&each| view.nodes[each].id == node)
}

/// The nodes [`can_cut`] allows, by SACM id, in the order of `view`.
pub fn cuttable_ids(view: &View) -> Vec<String> {
    let allowed = cuttable(view, &af_layout::outline(view));
    view.nodes
        .iter()
        .enumerate()
        .filter(|(n, _)| allowed.contains(n))
        .map(|(_, node)| node.id.clone())
        .collect()
}

/// The nodes [`can_cut`] allows, by index, from the diagram's outline.
fn cuttable(view: &View, outline: &[af_layout::OutlineRow]) -> HashSet<usize> {
    let present: HashSet<&str> = view.nodes.iter().map(|each| each.id.as_str()).collect();
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| {
            edge.kind == EdgeKind::SupportedBy
                && !edge.to_relationship
                && edge.from != edge.to
                && present.contains(edge.from.as_str())
        })
        .map(|edge| edge.to.as_str())
        .collect();
    outline
        .iter()
        .filter(|row| !row.reference && row.level > 1)
        .map(|row| row.node)
        .filter(|&node| {
            let found = &view.nodes[node];
            matches!(found.kind, NodeKind::Goal | NodeKind::Strategy)
                && found.away.is_none()
                && supported.contains(found.id.as_str())
        })
        .collect()
}

/// `view` split at `cuts`, in their order: the first fragment, then one
/// for each cut, numbered so.
///
/// # Errors
///
/// [`NotACut`] for the first node of `cuts` the diagram cannot be cut at
/// ([`can_cut`]), or that is in `cuts` twice.
pub fn split(view: &View, cuts: &[&str]) -> Result<Vec<Fragment>, NotACut> {
    let count = view.nodes.len();
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    let outline = af_layout::outline(view);
    let allowed = cuttable(view, &outline);
    let mut seen = HashSet::new();
    for cut in cuts {
        let fine = index.get(cut).is_some_and(|node| allowed.contains(node));
        if !seen.insert(*cut) || !fine {
            return Err(NotACut((*cut).to_owned()));
        }
    }
    let cut_of: HashMap<usize, usize> = cuts
        .iter()
        .enumerate()
        .filter_map(|(place, id)| Some((*index.get(id)?, place + 1)))
        .collect();

    // Each node's parent in the tree the diagram is laid out from: the
    // nearest row above it a level up, for the row that is not a reference.
    let mut parent: Vec<Option<usize>> = vec![None; count];
    let mut path: Vec<(usize, usize)> = Vec::new();
    for row in outline {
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
    // relationship reaches, so the tree mostly hangs it there; it goes with
    // the node the relationship leaves, in whose fragment the line is drawn,
    // wherever the tree hangs it: the first of them, as a node of several
    // parents is drawn where its first parent is (DX10).
    let mut belongs = parent.clone();
    let mut placed: HashSet<usize> = HashSet::new();
    for edge in &view.edges {
        if edge.kind != EdgeKind::Challenge || !edge.to_relationship {
            continue;
        }
        let Some(&challenger) = index.get(edge.from.as_str()) else {
            continue;
        };
        let lines = || {
            view.edges.iter().filter(|each| {
                each.relationship == edge.to
                    && !each.to_relationship
                    && index.contains_key(each.from.as_str())
                    && index.contains_key(each.to.as_str())
            })
        };
        let challenged = lines()
            .find(|each| index.get(each.to.as_str()).copied() == parent[challenger])
            .or_else(|| lines().next());
        if let Some(&from) = challenged.and_then(|each| index.get(each.from.as_str()))
            && placed.insert(challenger)
        {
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

    // The fragment each relationship's line is drawn in: its first line's
    // source's home, as a challenge of a relationship points at its first
    // line. A challenge of a relationship is drawn there, its challenger a
    // copy when its home is another fragment (a cut, or a node the tree
    // hangs elsewhere); a challenge of that challenge goes with it.
    let mut drawn_in: HashMap<&str, usize> = HashMap::new();
    for edge in view.edges.iter().filter(|edge| !edge.to_relationship) {
        if let (Some(&from), true) = (
            index.get(edge.from.as_str()),
            index.contains_key(edge.to.as_str()),
        ) {
            drawn_in
                .entry(edge.relationship.as_str())
                .or_insert(home[from]);
        }
    }
    loop {
        let mut more = false;
        for edge in view.edges.iter().filter(|edge| edge.to_relationship) {
            if drawn_in.contains_key(edge.relationship.as_str())
                || !index.contains_key(edge.from.as_str())
            {
                continue;
            }
            if let Some(&fragment) = drawn_in.get(edge.to.as_str()) {
                drawn_in.insert(edge.relationship.as_str(), fragment);
                more = true;
            }
        }
        if !more {
            break;
        }
    }

    let ends = |edge: &af_gsn::view::Edge| -> Option<(usize, Option<usize>)> {
        let from = *index.get(edge.from.as_str())?;
        if edge.to_relationship {
            return Some((from, None));
        }
        Some((from, Some(*index.get(edge.to.as_str())?)))
    };

    // Whether a node has an argument of its own.
    let argued = |node: usize| {
        view.edges.iter().any(|edge| {
            edge.kind == EdgeKind::SupportedBy
                && matches!(ends(edge), Some((above, Some(_))) if above == node)
        })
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
            // A goal challenged here whose argument is elsewhere says so too.
            let continues = edge.kind == EdgeKind::SupportedBy
                || (edge.kind == EdgeKind::Challenge && argued(to));
            if continues && !down.contains(&to) {
                down.push(to);
            }
        }
        // The challengers of relationships drawn here whose home is not. One
        // with an argument of its own has it there, and says so: without the
        // mark it would look undeveloped (#1773).
        let challenges = |edge: &af_gsn::view::Edge| {
            edge.to_relationship && drawn_in.get(edge.to.as_str()) == Some(&fragment)
        };
        for edge in view.edges.iter().filter(|edge| challenges(edge)) {
            if let Some(&from) = index.get(edge.from.as_str())
                && home[from] != fragment
            {
                copies.insert(from);
                if argued(from) && !down.contains(&from) {
                    down.push(from);
                }
            }
        }
        drawn.extend(&copies);
        let edges: Vec<af_gsn::view::Edge> = view
            .edges
            .iter()
            .filter(|edge| match ends(edge) {
                Some((_, None)) => challenges(edge),
                Some((from, Some(to))) => home[from] == fragment && drawn.contains(&to),
                None => false,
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
            // The fragments it is repeated in, under a node it supports:
            // its tree parent's first.
            let node = index[cut.as_str()];
            let mut supporting: Vec<usize> = view
                .edges
                .iter()
                .filter(|edge| edge.kind == EdgeKind::SupportedBy)
                .filter_map(|edge| match ends(edge) {
                    Some((p, Some(to))) if to == node && home[p] != fragment => Some(p),
                    _ => None,
                })
                .collect();
            supporting.sort_by_key(|&p| Some(p) != parent[node]);
            let mut from: Vec<usize> = Vec::new();
            for p in supporting {
                if !from.contains(&home[p]) {
                    from.push(home[p]);
                }
            }
            // Supported only from within its own fragment, by a loop: where
            // the tree hangs it.
            if from.is_empty() {
                from.extend(parent[node].map(|p| home[p]));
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
                confidence: view
                    .confidence
                    .iter()
                    .filter(|entry| drawn.iter().any(|&n| view.nodes[n].id == entry.id))
                    .cloned()
                    .collect(),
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
