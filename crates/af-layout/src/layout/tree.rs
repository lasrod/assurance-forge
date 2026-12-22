//! The tree a view is drawn as: each relationship classified, each node under
//! one parent, and the tree placed; and the outline read from it.

use crate::layout::Sized;
use crate::layout::balls::BallRoom;
use crate::layout::measures::{
    CHALLENGED_GAP, H_GAP, MARGIN, NECK_GAP, SHELF_ASPECT, SHELF_GAP, SHELF_WIDTH, SIDE_GAP,
    STACK_GAP, V_GAP,
};
use crate::model::Point;
use af_gsn::view::{EdgeKind, NodeKind, View};
use std::collections::{HashMap, HashSet, VecDeque};

/// What a link's arrow points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// A node, by its index in [`View::nodes`].
    Node(usize),
    /// Another link, by its index among the links: a challenge of a
    /// relationship points at that relationship's first edge.
    Link(usize),
}

/// An edge of the view whose ends were found.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Link {
    /// The edge's index in [`View::edges`].
    pub(crate) edge: usize,
    pub(crate) from: usize,
    pub(crate) to: Target,
}

/// The view's edges whose ends are found, in the view's order. The view
/// gives no other.
pub(crate) fn links(view: &View) -> Vec<Link> {
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    // Each edge with its `from` node, and its `to` node unless it names a
    // relationship.
    let mut kept: Vec<(usize, usize, Option<usize>)> = view
        .edges
        .iter()
        .enumerate()
        .filter_map(|(e, edge)| {
            let from = *index.get(edge.from.as_str())?;
            if edge.to_relationship {
                Some((e, from, None))
            } else {
                Some((e, from, Some(*index.get(edge.to.as_str())?)))
            }
        })
        .collect();
    // A challenge of a relationship that has no link left goes too.
    loop {
        let drawn: HashSet<&str> = kept
            .iter()
            .map(|&(e, _, _)| view.edges[e].relationship.as_str())
            .collect();
        let before = kept.len();
        kept.retain(|&(e, _, to)| to.is_some() || drawn.contains(view.edges[e].to.as_str()));
        if kept.len() == before {
            break;
        }
    }
    let mut first: HashMap<&str, usize> = HashMap::new();
    for (i, &(e, _, _)) in kept.iter().enumerate() {
        first
            .entry(view.edges[e].relationship.as_str())
            .or_insert(i);
    }
    kept.iter()
        .map(|&(e, from, to)| Link {
            edge: e,
            from,
            to: match to {
                Some(node) => Target::Node(node),
                None => Target::Link(first[view.edges[e].to.as_str()]),
            },
        })
        .collect()
}

/// One row of the argument's outline: a node and how deep it sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    /// The node's index in [`View::nodes`].
    pub node: usize,
    /// 1 for a root.
    pub level: usize,
    /// A reference: the node again, under another of its parents than the
    /// one the diagram places it by (SP8). A leaf: what is under the node is
    /// listed under its own row.
    pub reference: bool,
    /// The index in [`View::edges`] of the line that puts it under the row
    /// above: the line the diagram places it by, or, for a reference, the
    /// other line it is listed by. `None` for a root. Every line drawn is
    /// one row's (#1291).
    pub edge: Option<usize>,
}

/// For each of an outline's rows, given as its node, level and whether it is
/// a reference, whether it is a reference that lists nothing a reader of the
/// argument needs: a node under itself, or a node again under a parent that
/// lists it already. The outline has these so that every line drawn is a
/// row's (#1291); a list of the argument for a reader (an agent's tree, the
/// exported page) leaves them out, as the outline did before.
pub fn repeated<K: Eq + std::hash::Hash + Clone>(
    rows: impl IntoIterator<Item = (K, usize, bool)>,
) -> Vec<bool> {
    // Each row's node and the node of the row it is listed under.
    let mut stack: Vec<(usize, K)> = Vec::new();
    let mut listed: Vec<(K, Option<K>, bool)> = Vec::new();
    for (node, level, reference) in rows {
        while stack.last().is_some_and(|(above, _)| *above >= level) {
            stack.pop();
        }
        let under = stack.last().map(|(_, parent)| parent.clone());
        stack.push((level, node.clone()));
        listed.push((node, under, reference));
    }
    let mut pairs: HashSet<(K, K)> = listed
        .iter()
        .filter(|(_, _, reference)| !reference)
        .filter_map(|(node, under, _)| Some((node.clone(), under.clone()?)))
        .collect();
    listed
        .into_iter()
        .map(|(node, under, reference)| {
            reference && under.is_none_or(|under| under == node || !pairs.insert((node, under)))
        })
        .collect()
}

/// The argument as a tree, depth first: the tree the diagram is laid out
/// from, so the outline and the picture agree. Under each node come the
/// nodes placed beside it (its context, and what challenges it), then the
/// nodes below it, each in edge order. A node it is also joined to by a
/// line that did not place it is listed again as a reference (SP8): a second
/// parent's premise or context, a challenger's second target, a second line
/// between the same two nodes. One by context or challenge after what is
/// beside it, one by support after what is below it. Every node has exactly
/// one row that is not a reference, and every line drawn is exactly one
/// row's (#1291).
pub fn outline(view: &View) -> Vec<OutlineRow> {
    let links = links(view);
    let tree = Tree::new(view, &links, view.nodes.len());
    // Every line the diagram draws is one row's (#1291): the line that placed
    // a node is its own row's, and any other gives the node at its lower end
    // a reference row under the node at its upper end. For a support,
    // context or neutral line, its premise or context under the node it
    // leaves; for a challenge, the challenger under what it challenges, or,
    // for a challenge of a line, under the node that line places, beside
    // which the challenger is drawn. By context and by challenge after what
    // is beside the node, by support after what is below it; each in edge
    // order.
    let mut also: Vec<[Vec<(usize, usize)>; 2]> = vec![[Vec::new(), Vec::new()]; view.nodes.len()];
    for (index, link) in links.iter().enumerate() {
        let (child, parent, side) = match (view.edges[link.edge].kind, link.to) {
            (EdgeKind::InContextOf, Target::Node(to)) => (to, link.from, 0),
            (EdgeKind::SupportedBy | EdgeKind::Neutral, Target::Node(to)) => (to, link.from, 1),
            (EdgeKind::Challenge, Target::Node(to)) => (link.from, to, 0),
            (EdgeKind::Challenge, Target::Link(target)) => {
                let challenged = &links[target];
                let anchor = match (view.edges[challenged.edge].kind, challenged.to) {
                    (EdgeKind::Challenge, _) => challenged.from,
                    (_, Target::Node(node)) => node,
                    (_, Target::Link(_)) => continue,
                };
                (link.from, anchor, 0)
            }
            _ => continue,
        };
        if tree.parent[child].is_some_and(|(_, by, _)| by == index) {
            continue;
        }
        also[parent][side].push((child, link.edge));
    }
    // The line each node's own row is placed by.
    let placed =
        |node: usize| tree.parent[node].and_then(|(_, by, _)| links.get(by).map(|link| link.edge));
    let mut rows = Vec::with_capacity(view.nodes.len());
    let mut stack: Vec<(usize, usize, bool, Option<usize>)> = tree
        .roots
        .iter()
        .rev()
        .map(|&root| (root, 1, false, None))
        .collect();
    while let Some((node, level, reference, edge)) = stack.pop() {
        rows.push(OutlineRow {
            node,
            level,
            reference,
            edge,
        });
        if reference {
            continue;
        }
        let own = |list: &Vec<usize>| {
            list.iter()
                .map(|&child| (child, level + 1, false, placed(child)))
                .collect::<Vec<_>>()
        };
        let again = |list: &Vec<(usize, usize)>| {
            list.iter()
                .map(|&(child, edge)| (child, level + 1, true, Some(edge)))
                .collect::<Vec<_>>()
        };
        let [context, support] = &also[node];
        let children: Vec<(usize, usize, bool, Option<usize>)> = own(&tree.beside[node])
            .into_iter()
            .chain(again(context))
            .chain(own(&tree.below[node]))
            .chain(again(support))
            .collect();
        stack.extend(children.into_iter().rev());
    }
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Left,
    Right,
}

impl Side {
    /// -1 for left, 1 for right.
    pub(crate) fn sign(self) -> f32 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }

    pub(crate) fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
        }
    }
}

/// Where a node sits against its tree parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// In the row below it.
    Below,
    /// In the lane on one side of it: its context, and a challenge of it.
    Lane(Side),
    /// Beside the line that comes down into it: a challenge of that
    /// relationship.
    Neck(Side),
}

/// What an edge asks of the tree, before the tree decides the slot.
#[derive(Clone, Copy, Debug)]
enum Want {
    Below,
    Beside,
    /// The child challenges the parent.
    ChallengeNode,
    /// The child challenges this link, which the parent hangs from.
    ChallengeLink(usize),
}

/// The spanning tree the diagram is placed from.
///
/// Placement follows the C++ application's (`core/gsn_layout.cpp` on the
/// `cpp` branch): support hangs below; context sits in a lane beside its
/// node, and so does a challenge of the node; and what is beside a node
/// pushes that node's children down, not sideways. A challenge of a
/// relationship sits beside that relationship's line, not beside one of its
/// ends.
pub(crate) struct Tree {
    /// For each node: its tree parent, the link that placed it, and where.
    pub(crate) parent: Vec<Option<(usize, usize, Slot)>>,
    /// The row below each node, in edge order.
    pub(crate) below: Vec<Vec<usize>>,
    /// The lanes left and right of each node, each from the node's row down.
    pub(crate) lanes: Vec<[Vec<usize>; 2]>,
    /// Left and right of the line into each node, each from the node up.
    pub(crate) necks: Vec<[Vec<usize>; 2]>,
    /// Everything in a node's lanes and necks, in edge order.
    pub(crate) beside: Vec<Vec<usize>>,
    /// The link that placed the node is challenged by a node placed for it.
    pub(crate) challenged: Vec<bool>,
    pub(crate) roots: Vec<usize>,
    /// The row of a node reached from a root through `Below` slots only. The
    /// rows of such nodes line up across the diagram.
    pub(crate) level: Vec<Option<usize>>,
}

impl Tree {
    pub(crate) fn new(view: &View, links: &[Link], count: usize) -> Self {
        let kind = |link: &Link| view.edges[link.edge].kind;
        let live = |link: &Link| {
            matches!(kind(link), EdgeKind::SupportedBy | EdgeKind::InContextOf)
                && link.to != Target::Node(link.from)
        };
        // GSN puts a Context, an Assumption and a Justification beside what
        // they belong to. A file may reach one by support instead of context;
        // it is still placed beside, and its line still drawn as the file
        // says.
        let side_kind = |n: usize| {
            matches!(
                view.nodes[n].kind,
                NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
            )
        };
        let mut supported = vec![false; count];
        let mut context_parent: Vec<Option<usize>> = vec![None; count];
        let mut has_outgoing = vec![false; count];
        for link in links.iter().filter(|link| live(link)) {
            let Target::Node(to) = link.to else { continue };
            has_outgoing[link.from] = true;
            if kind(link) == EdgeKind::SupportedBy && !side_kind(to) {
                supported[to] = true;
            } else {
                context_parent[to].get_or_insert(link.from);
            }
        }
        // Beside its first parent: a node that supports nothing itself and
        // is one of those three kinds, or is reached only as context.
        // Anything else hangs below.
        let attached = |n: usize| !supported[n] && !has_outgoing[n] && context_parent[n].is_some();

        // Each node's candidate children, in edge order: live support and
        // context and the challenges first, then what is drawn neutral,
        // which places only what nothing else has.
        let mut candidates: Vec<Vec<(usize, usize, Want)>> = vec![Vec::new(); count];
        for (i, link) in links.iter().enumerate() {
            match (kind(link), link.to) {
                (EdgeKind::SupportedBy | EdgeKind::InContextOf, Target::Node(to))
                    if to != link.from =>
                {
                    if !attached(to) {
                        candidates[link.from].push((to, i, Want::Below));
                    } else if context_parent[to] == Some(link.from) {
                        candidates[link.from].push((to, i, Want::Beside));
                    }
                }
                (EdgeKind::Challenge, Target::Node(to)) if to != link.from => {
                    candidates[to].push((link.from, i, Want::ChallengeNode));
                }
                (EdgeKind::Challenge, Target::Link(target)) => {
                    // The end the challenged link places: what challenges
                    // for a challenge, the premise or context otherwise.
                    let challenged = &links[target];
                    let anchor = match (kind(challenged), challenged.to) {
                        (EdgeKind::Challenge, _) => challenged.from,
                        (_, Target::Node(node)) => node,
                        (_, Target::Link(_)) => continue,
                    };
                    if anchor != link.from {
                        candidates[anchor].push((link.from, i, Want::ChallengeLink(target)));
                    }
                }
                _ => {}
            }
        }
        for (i, link) in links.iter().enumerate() {
            if let (EdgeKind::Neutral, Target::Node(to)) = (kind(link), link.to)
                && to != link.from
            {
                candidates[link.from].push((to, i, Want::Below));
            }
        }
        // A node supported from more than one parent hangs from one a row
        // above it, so it sits below every node it supports. The lines from
        // its other parents are drawn all the same, routed around the nodes.
        let neutral: Vec<bool> = links
            .iter()
            .map(|link| kind(link) == EdgeKind::Neutral)
            .collect();
        let preferred = deepest_parents(count, &candidates, &neutral);
        for list in &mut candidates {
            list.retain(|&(child, link, want)| {
                !matches!(want, Want::Below) || preferred[child] == Some(link)
            });
        }
        let mut has_incoming = vec![false; count];
        for (child, _, _) in candidates.iter().flatten() {
            has_incoming[*child] = true;
        }

        let mut tree = Tree {
            parent: vec![None; count],
            below: vec![Vec::new(); count],
            lanes: vec![[Vec::new(), Vec::new()]; count],
            necks: vec![[Vec::new(), Vec::new()]; count],
            beside: vec![Vec::new(); count],
            challenged: vec![false; count],
            roots: Vec::new(),
            level: vec![None; count],
        };
        // The side with fewer on it; the right when they are level.
        let fewer = |sides: &[Vec<usize>; 2]| {
            if sides[0].len() < sides[1].len() {
                Side::Left
            } else {
                Side::Right
            }
        };
        let mut placed = vec![false; count];
        // Roots: nothing reaches them, in document order; then, for a cycle
        // nothing outside reaches, its first node that is not merely attached
        // as context, which its parent's turn places beside it.
        let first_roots: Vec<usize> = (0..count).filter(|n| !has_incoming[*n]).collect();
        let cycles: Vec<usize> = (0..count).filter(|n| !attached(*n)).collect();
        let rest: Vec<usize> = (0..count).collect();
        for root in first_roots.into_iter().chain(cycles).chain(rest) {
            if placed[root] {
                continue;
            }
            placed[root] = true;
            tree.roots.push(root);
            tree.level[root] = Some(0);
            // Depth first, keeping edge order.
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                let slot = tree.parent[node].map(|(_, _, slot)| slot);
                let incoming = tree.parent[node].map(|(_, link, _)| link);
                // A node beside another keeps what is beside it on its far
                // side, and what challenges it below, so the space between
                // the two stays clear for the line that joins them.
                let outward = match slot {
                    Some(Slot::Lane(side) | Slot::Neck(side)) => Some(side),
                    _ => None,
                };
                let mut next = Vec::new();
                for &(child, link, want) in &candidates[node] {
                    if placed[child] {
                        continue;
                    }
                    placed[child] = true;
                    let lane = outward.unwrap_or_else(|| fewer(&tree.lanes[node]));
                    let challenges_incoming =
                        matches!(want, Want::ChallengeLink(target) if incoming == Some(target));
                    let slot = match want {
                        Want::Below => Slot::Below,
                        Want::Beside => Slot::Lane(lane),
                        Want::ChallengeNode | Want::ChallengeLink(_) if outward.is_some() => {
                            Slot::Below
                        }
                        Want::ChallengeLink(_) if challenges_incoming => {
                            Slot::Neck(fewer(&tree.necks[node]))
                        }
                        Want::ChallengeNode | Want::ChallengeLink(_) => Slot::Lane(lane),
                    };
                    if challenges_incoming {
                        tree.challenged[node] = true;
                    }
                    tree.parent[child] = Some((node, link, slot));
                    match slot {
                        Slot::Below => {
                            // What challenges the line into a node in a
                            // right-hand lane goes first, nearest that line.
                            if challenges_incoming && outward == Some(Side::Right) {
                                tree.below[node].insert(0, child);
                            } else {
                                tree.below[node].push(child);
                            }
                            tree.level[child] = tree.level[node].map(|level| level + 1);
                        }
                        Slot::Lane(side) => {
                            tree.lanes[node][side.index()].push(child);
                            tree.beside[node].push(child);
                        }
                        Slot::Neck(side) => {
                            tree.necks[node][side.index()].push(child);
                            tree.beside[node].push(child);
                        }
                    }
                    next.push(child);
                }
                stack.extend(next.into_iter().rev());
            }
        }
        tree
    }
}

/// For each node, the support link it hangs from: one from a parent a level
/// above it, the first in link order. A level is the longest chain of
/// support down from a node nothing supports. A cycle is broken where a
/// search depth first, from those nodes and then the rest in order, first
/// comes back to a node it is still inside: that link joins no level, and
/// places nothing, but it is still drawn.
///
/// A link drawn neutral (`neutral`, by link) counts only for a node that no
/// live support or context reaches: it places only what nothing else has,
/// so it neither sets a node's level nor takes it from its real parent.
fn deepest_parents(
    count: usize,
    candidates: &[Vec<(usize, usize, Want)>],
    neutral: &[bool],
) -> Vec<Option<usize>> {
    let mut live = vec![false; count];
    for &(child, link, want) in candidates.iter().flatten() {
        if matches!(want, Want::Below) && !neutral[link] {
            live[child] = true;
        }
    }
    let below: Vec<Vec<(usize, usize)>> = candidates
        .iter()
        .map(|list| {
            list.iter()
                .filter(|&&(child, link, want)| {
                    matches!(want, Want::Below) && !(neutral[link] && live[child])
                })
                .map(|&(child, link, _)| (child, link))
                .collect()
        })
        .collect();
    let mut supported = vec![false; count];
    for &(child, _) in below.iter().flatten() {
        supported[child] = true;
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        Not,
        Inside,
        Done,
    }
    let mut seen = vec![Seen::Not; count];
    let mut back = HashSet::new();
    let starts = (0..count).filter(|&n| !supported[n]).chain(0..count);
    for start in starts {
        if seen[start] != Seen::Not {
            continue;
        }
        seen[start] = Seen::Inside;
        let mut stack = vec![(start, 0usize)];
        while let Some(top) = stack.last_mut() {
            let node = top.0;
            let Some(&(child, link)) = below[node].get(top.1) else {
                seen[node] = Seen::Done;
                stack.pop();
                continue;
            };
            top.1 += 1;
            match seen[child] {
                Seen::Not => {
                    seen[child] = Seen::Inside;
                    stack.push((child, 0));
                }
                Seen::Inside => {
                    back.insert(link);
                }
                Seen::Done => {}
            }
        }
    }

    let mut waiting = vec![0usize; count];
    for &(child, link) in below.iter().flatten() {
        if !back.contains(&link) {
            waiting[child] += 1;
        }
    }
    let mut level = vec![0usize; count];
    let mut ready: VecDeque<usize> = (0..count).filter(|&n| waiting[n] == 0).collect();
    while let Some(node) = ready.pop_front() {
        for &(child, link) in &below[node] {
            if back.contains(&link) {
                continue;
            }
            level[child] = level[child].max(level[node] + 1);
            waiting[child] -= 1;
            if waiting[child] == 0 {
                ready.push_back(child);
            }
        }
    }

    let mut preferred: Vec<Option<usize>> = vec![None; count];
    for (parent, list) in below.iter().enumerate() {
        for &(child, link) in list {
            if back.contains(&link) || level[parent] + 1 != level[child] {
                continue;
            }
            if preferred[child].is_none_or(|first| link < first) {
                preferred[child] = Some(link);
            }
        }
    }
    preferred
}

/// How far something reaches from a node's centre.
#[derive(Clone, Copy, Debug, Default)]
struct Extent {
    left: f32,
    right: f32,
    up: f32,
    down: f32,
}

/// Where the nodes are.
pub(crate) struct Placed {
    /// The centre of each node's shape.
    pub(crate) centres: Vec<Point>,
    /// For each node, the top of the clear band between what is beside it
    /// and the row below it, which is `V_GAP` tall. The lines to that row
    /// bend inside it.
    pub(crate) band_top: Vec<f32>,
    /// For each node, the room for labels left above its row, below the
    /// band the lines into it bend in (#818): nothing for most.
    pub(crate) label_room: Vec<f32>,
    /// The trees on each shelf, by their roots' order.
    pub(crate) shelves: Vec<Vec<usize>>,
}

/// `room` is what the labels of the balls on the lines into the nodes need
/// (E13); nothing for most. `label_room` is, for each node, the room left
/// between the band under it and the row of its children, where the lines
/// into that row run straight down, for the labels of the marks on them
/// that found no clear place in the band (#818); nothing for most. Rows
/// line up across a shelf, so a row of the shelf takes the most any node a
/// row above it asks for. `shelves`, where given, are the trees on each
/// shelf as a layout without that room put them: the room moves no tree to
/// another shelf.
pub(crate) fn place(
    tree: &Tree,
    sized: &[Sized],
    room: &BallRoom,
    label_room: &[f32],
    shelves: Option<Vec<Vec<usize>>>,
) -> Placed {
    let count = sized.len();
    // What a node itself reaches, decorators included.
    let own = |n: usize| {
        let (rect, footprint) = (sized[n].shape.rect, sized[n].footprint);
        Extent {
            left: rect.width / 2.0 - footprint.x,
            right: footprint.right() - rect.width / 2.0,
            up: rect.height / 2.0 - footprint.y,
            down: footprint.bottom() - rect.height / 2.0,
        }
    };
    let children = |n: usize| {
        let sides = tree.necks[n].iter().chain(&tree.lanes[n]);
        sides.flatten().chain(&tree.below[n]).copied()
    };

    // Parents before children, and the root each node's tree grows from.
    let mut order = Vec::with_capacity(count);
    let mut tree_of = vec![0usize; count];
    for (t, &root) in tree.roots.iter().enumerate() {
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            order.push(node);
            tree_of[node] = t;
            stack.extend(children(node));
        }
    }

    // Children first: what each node's subtree reaches, and where each child
    // sits from its parent's centre.
    let mut reach = vec![Extent::default(); count];
    let mut cluster_down = vec![0.0f32; count];
    let mut offset = vec![Point { x: 0.0, y: 0.0 }; count];
    for &node in order.iter().rev() {
        let me = own(node);
        // The node and its lanes. A lane's first node is level with it, and
        // the rest go down from there, their near sides in line.
        let mut cluster = me;
        for side in [Side::Left, Side::Right] {
            let lane = &tree.lanes[node][side.index()];
            let gap = if lane.iter().any(|&item| tree.challenged[item]) {
                CHALLENGED_GAP
            } else {
                SIDE_GAP
            };
            let gap = lane.iter().fold(gap, |gap, &item| gap.max(room.lane[item]));
            let edge = match side {
                Side::Left => me.left,
                Side::Right => me.right,
            };
            let mut y = 0.0;
            let mut previous: Option<usize> = None;
            for &item in lane {
                let inside = reach[item];
                if let Some(previous) = previous {
                    y += reach[previous].down + STACK_GAP + inside.up;
                }
                previous = Some(item);
                let (near, far) = match side {
                    Side::Left => (inside.right, inside.left),
                    Side::Right => (inside.left, inside.right),
                };
                offset[item] = Point {
                    x: side.sign() * (edge + gap + near),
                    y,
                };
                let out = edge + gap + near + far;
                match side {
                    Side::Left => cluster.left = cluster.left.max(out),
                    Side::Right => cluster.right = cluster.right.max(out),
                }
                cluster.up = cluster.up.max(inside.up - y);
                cluster.down = cluster.down.max(y + inside.down);
            }
        }
        cluster_down[node] = cluster.down;

        // Above them, what challenges the line into the node: beside that
        // line, from the node up.
        let mut all = cluster;
        for side in [Side::Left, Side::Right] {
            let neck = &tree.necks[node][side.index()];
            let gap = if neck.iter().any(|&item| tree.challenged[item]) {
                CHALLENGED_GAP
            } else {
                SIDE_GAP
            };
            let mut top = cluster.up + NECK_GAP - STACK_GAP;
            for &item in neck {
                let inside = reach[item];
                let (near, far) = match side {
                    Side::Left => (inside.right, inside.left),
                    Side::Right => (inside.left, inside.right),
                };
                top += STACK_GAP + inside.down;
                offset[item] = Point {
                    x: side.sign() * (gap + near),
                    y: -top,
                };
                top += inside.up;
                let out = gap + near + far;
                match side {
                    Side::Left => all.left = all.left.max(out),
                    Side::Right => all.right = all.right.max(out),
                }
                all.up = all.up.max(top);
            }
        }

        // Below them, the row of children, centred under the node. A ball's
        // label beside the line into a child lies on one side or the other
        // of it, by where the line comes from: the row keeps room for it on
        // both, so it reaches no neighbour.
        let row = &tree.below[node];
        if let (Some(&first), Some(&last)) = (row.first(), row.last()) {
            let left = |child: usize| reach[child].left.max(room.row[child]);
            let right = |child: usize| reach[child].right.max(room.row[child]);
            let mut xs = Vec::with_capacity(row.len());
            let mut x = 0.0;
            for (k, &child) in row.iter().enumerate() {
                if k > 0 {
                    x += right(row[k - 1]) + H_GAP + left(child);
                }
                xs.push(x);
            }
            let mut shift = -x / 2.0;
            // Under a node that is beside another, the row stays off the
            // space between the two.
            let row_left = shift - left(first);
            let row_right = x + shift + right(last);
            match tree.parent[node].map(|(_, _, slot)| slot) {
                Some(Slot::Lane(Side::Right) | Slot::Neck(Side::Right)) if row_left < -me.left => {
                    shift += -me.left - row_left;
                }
                Some(Slot::Lane(Side::Left) | Slot::Neck(Side::Left)) if row_right > me.right => {
                    shift -= row_right - me.right;
                }
                _ => {}
            }
            let row_up = row.iter().map(|&c| reach[c].up).fold(0.0, f32::max);
            let row_down = row.iter().map(|&c| reach[c].down).fold(0.0, f32::max);
            let y = cluster.down + V_GAP + label_room[node] + row_up;
            for (&child, x) in row.iter().zip(&xs) {
                offset[child] = Point { x: x + shift, y };
            }
            all.left = all.left.max(left(first) - shift);
            all.right = all.right.max(x + shift + right(last));
            all.down = all.down.max(y + row_down);
        }
        reach[node] = all;
    }

    // The roots' trees side by side, in shelves: a case of many trees would
    // otherwise be one strip, too wide to see whole. A shelf is about as wide
    // as the trees' area at a screen's proportions, never narrower than the
    // widest tree or than `SHELF_WIDTH`, so a few trees stay in one row. The
    // roots keep their order, left to right and then down.
    let widths: Vec<f32> = tree
        .roots
        .iter()
        .map(|&root| reach[root].left + reach[root].right)
        .collect();
    let shelves = shelves.unwrap_or_else(|| {
        let area: f32 = tree
            .roots
            .iter()
            .zip(&widths)
            .map(|(&root, width)| (width + H_GAP) * (reach[root].up + reach[root].down + V_GAP))
            .sum();
        let widest = widths.iter().copied().fold(0.0, f32::max);
        let limit = widest.max((area * SHELF_ASPECT).sqrt()).max(SHELF_WIDTH);
        let mut shelves: Vec<Vec<usize>> = Vec::new();
        let mut used = f32::INFINITY;
        for (t, width) in widths.iter().enumerate() {
            if used + H_GAP + width > limit {
                shelves.push(Vec::new());
                used = -H_GAP;
            }
            used += H_GAP + width;
            if let Some(shelf) = shelves.last_mut() {
                shelf.push(t);
            }
        }
        shelves
    });
    let mut shelf_of = vec![0usize; tree.roots.len()];
    for (s, shelf) in shelves.iter().enumerate() {
        for &t in shelf {
            shelf_of[t] = s;
        }
    }

    let mut centres = vec![Point { x: 0.0, y: 0.0 }; count];
    let mut band_top = vec![0.0f32; count];
    // The room above each node's row: its parent's, or its row's; none
    // above a node beside another.
    let mut room_above: Vec<f32> = (0..count)
        .map(|node| match tree.parent[node] {
            Some((parent, _, Slot::Below)) => label_room[parent],
            _ => 0.0,
        })
        .collect();
    let mut top = MARGIN;
    for (s, shelf) in shelves.iter().enumerate() {
        let mine = |node: &usize| shelf_of[tree_of[*node]] == s;
        // The rows that line up across the shelf: each as tall as its
        // tallest node with what is beside it.
        let rows = order
            .iter()
            .filter(|node| mine(node))
            .filter_map(|&node| tree.level[node])
            .max()
            .map_or(0, |level| level + 1);
        let mut row_up = vec![0.0f32; rows];
        let mut row_down = vec![0.0f32; rows];
        let mut row_room = vec![0.0f32; rows];
        for &node in order.iter().filter(|node| mine(node)) {
            if let Some(level) = tree.level[node] {
                row_up[level] = row_up[level].max(reach[node].up);
                row_down[level] = row_down[level].max(cluster_down[node]);
                row_room[level] = row_room[level].max(room_above[node]);
            }
        }
        let mut row_y = vec![0.0f32; rows];
        let mut y = top;
        for level in 0..rows {
            row_y[level] = y + row_room[level] + row_up[level];
            y = row_y[level] + row_down[level] + V_GAP;
        }

        let mut x = MARGIN;
        for &t in shelf {
            let root = tree.roots[t];
            centres[root] = Point {
                x: x + reach[root].left,
                y: 0.0,
            };
            x += widths[t] + H_GAP;
        }
        let mut bottom = top;
        for &node in order.iter().filter(|node| mine(node)) {
            if let Some((parent, _, _)) = tree.parent[node] {
                centres[node] = Point {
                    x: centres[parent].x + offset[node].x,
                    y: centres[parent].y + offset[node].y,
                };
            }
            match tree.level[node] {
                Some(level) => {
                    centres[node].y = row_y[level];
                    band_top[node] = row_y[level] + row_down[level];
                    room_above[node] = row_room[level];
                }
                None => band_top[node] = centres[node].y + cluster_down[node],
            }
            bottom = bottom.max(centres[node].y + own(node).down);
        }
        top = bottom + SHELF_GAP;
    }
    Placed {
        centres,
        band_top,
        label_room: room_above,
        shelves,
    }
}
