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
///
/// A challenge line holds when what it is from and the line itself do, and
/// each of these holds when no line against it does. Settled from those
/// nothing is against, each once, however long the chain. What is then left
/// waits for a circle: the lines of a circle nothing outside answers stand,
/// and what only waited for them is settled from that. A circle that what
/// it waited for breaks up is looked at again, by itself: circles one after
/// another are each looked at twice at most, and only circles within
/// circles, each broken up by the one before it, take longer.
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
    // The lines first, then the challengers and the challenge relationships.
    let mut things: HashMap<&str, usize> = HashMap::new();
    for edge in &lines {
        for id in [edge.from.as_str(), edge.relationship.as_str()] {
            let next = lines.len() + things.len();
            things.entry(id).or_insert(next);
        }
    }
    let count = lines.len() + things.len();
    // What each waits for, and what waits for it.
    let mut needs: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (line, edge) in lines.iter().enumerate() {
        needs[line] = vec![
            things[edge.from.as_str()],
            things[edge.relationship.as_str()],
        ];
        if let Some(&against) = things.get(edge.to.as_str()) {
            needs[against].push(line);
        }
    }
    let mut circuit = Circuit::new(lines.len(), needs);
    let is_defeated: Vec<bool> = lines
        .iter()
        .map(|edge| edge.defeated || defeated.contains(edge.from.as_str()))
        .collect();
    for (line, _) in is_defeated.iter().enumerate().filter(|(_, is)| **is) {
        circuit.holds[line] = Some(false);
    }
    circuit.settle();
    lines
        .into_iter()
        .enumerate()
        .map(|(line, edge)| {
            let standing = match (is_defeated[line], circuit.holds[line]) {
                (true, _) => Standing::Defeated,
                (_, Some(false)) => Standing::Answered,
                _ => Standing::Stands,
            };
            (edge, standing)
        })
        .collect()
}

/// Lines, numbered below `lines`, and the things they are from and draw:
/// which of them hold.
struct Circuit {
    lines: usize,
    needs: Vec<Vec<usize>>,
    needed_by: Vec<Vec<usize>>,
    holds: Vec<Option<bool>>,
}

impl Circuit {
    fn new(lines: usize, needs: Vec<Vec<usize>>) -> Self {
        let mut needed_by = vec![Vec::new(); needs.len()];
        for (at, of) in needs.iter().enumerate() {
            for &need in of {
                needed_by[need].push(at);
            }
        }
        Self {
            lines,
            holds: vec![None; needs.len()],
            needs,
            needed_by,
        }
    }

    fn settle(&mut self) {
        let mut waits: Vec<usize> = self.needs.iter().map(Vec::len).collect();
        let mut settled: Vec<usize> = Vec::new();
        for at in 0..self.needs.len() {
            if self.holds[at].is_none() && waits[at] == 0 {
                self.holds[at] = Some(true);
            }
            if self.holds[at].is_some() {
                settled.push(at);
            }
        }
        self.follow(&mut settled, &mut waits);
        // The circles of those left, each after what it waits for: the last
        // of the list is the next to settle.
        let mut place = vec![usize::MAX; self.needs.len()];
        let mut circles = self.circles((0..self.needs.len()).collect(), &mut place);
        while let Some(circle) = circles.pop() {
            // One that what came before it settled in part is no circle now:
            // what is left of it alone is looked at again, for others.
            if circle.iter().any(|&at| self.holds[at].is_some()) {
                circles.extend(self.circles(circle, &mut place));
                continue;
            }
            for at in circle {
                self.holds[at] = Some(true);
                settled.push(at);
            }
            self.follow(&mut settled, &mut waits);
        }
    }

    /// The circles that those of `among` not settled make of what they wait
    /// for, one alone a circle too, each before what it waits for. `place`
    /// is room for a number per thing, whatever it holds.
    fn circles(&self, among: Vec<usize>, place: &mut [usize]) -> Vec<Vec<usize>> {
        let mut left = among;
        left.retain(|&at| self.holds[at].is_none());
        for (n, &at) in left.iter().enumerate() {
            place[at] = n;
        }
        let next: Vec<Vec<usize>> = left
            .iter()
            .map(|&at| {
                let needs = self.needs[at].iter().map(|&need| (need, place[need]));
                needs
                    .filter(|&(need, n)| left.get(n) == Some(&need))
                    .map(|(_, n)| n)
                    .collect()
            })
            .collect();
        let mut circles = crate::wellformed::strongly_connected(&next);
        circles.reverse();
        for n in circles.iter_mut().flatten() {
            *n = left[*n];
        }
        circles
    }

    /// Settles what the `settled` settle, and what those do.
    fn follow(&mut self, settled: &mut Vec<usize>, waits: &mut [usize]) {
        while let Some(at) = settled.pop() {
            for n in 0..self.needed_by[at].len() {
                let by = self.needed_by[at][n];
                waits[by] -= 1;
                if self.holds[by].is_some() {
                    continue;
                }
                // A line fails with either of its two; anything else, with
                // one line that holds against it.
                let fails = self.holds[at] == Some(by >= self.lines);
                if fails || waits[by] == 0 {
                    self.holds[by] = Some(!fails);
                    settled.push(by);
                }
            }
        }
    }
}
