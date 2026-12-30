//! What stands below what in the argument (FN10, "Under").

use std::collections::HashMap;

use af_gsn::view::{EdgeKind, View};

/// For each element drawn, what stands right below it: its support, its
/// context and its challenges. A line is a point of its own after the elements,
/// as a line may be challenged: what challenges it stands below its upper end.
#[derive(Clone, Debug, Default)]
pub(crate) struct Below {
    of: Vec<Vec<usize>>,
    /// How many of the points are elements.
    elements: usize,
    /// Of an away element, the element it repeats, where the argument for it
    /// is; of a module or contract reference, all that module holds.
    cites: Vec<Option<Cites>>,
    /// The elements each module holds itself, by the module's id.
    held: HashMap<String, Vec<usize>>,
    /// Whether anything stands above the element.
    has_above: Vec<bool>,
}

#[derive(Clone, Debug)]
enum Cites {
    Element(usize),
    Module(String),
}

impl Below {
    pub(crate) fn new(view: &View) -> Self {
        let elements = view.nodes.len();
        let mut points: HashMap<&str, usize> = HashMap::new();
        for (place, node) in view.nodes.iter().enumerate() {
            points.entry(node.id.as_str()).or_insert(place);
        }
        let mut count = elements;
        for edge in &view.edges {
            points.entry(edge.relationship.as_str()).or_insert_with(|| {
                count += 1;
                count - 1
            });
        }
        let mut of = vec![Vec::new(); count];
        let mut has_above = vec![false; elements];
        for edge in &view.edges {
            let (above, below) = match edge.kind {
                EdgeKind::Challenge => (&edge.to, &edge.from),
                _ => (&edge.from, &edge.to),
            };
            let line = points.get(edge.relationship.as_str());
            if let Some(&above) = points.get(above.as_str())
                && let Some(under) = of.get_mut(above)
            {
                let below = points.get(below.as_str());
                if let Some(has) = below.and_then(|&below| has_above.get_mut(below)) {
                    *has = true;
                }
                under.extend(below.into_iter().chain(line));
            }
        }
        let mut held: HashMap<String, Vec<usize>> = HashMap::new();
        for (place, node) in view.nodes.iter().enumerate() {
            if let Some(module) = &node.module {
                held.entry(module.clone()).or_default().push(place);
            }
        }
        let cites = view.nodes.iter().map(|node| {
            let away = node.away.as_ref();
            let element = away.and_then(|away| points.get(away.cites.as_str()));
            let module = node.reference.as_ref();
            element
                .map(|&place| Cites::Element(place))
                .or_else(|| module.map(|module| Cites::Module(module.names.clone())))
        });
        Self {
            cites: cites.collect(),
            of,
            elements,
            held,
            has_above,
        }
    }

    /// Whether each element stands below the element at `top`, to the end:
    /// into other modules through what an away element repeats, and through a
    /// reference to a module. `top` itself does not. `inside` gives a module
    /// and those within it.
    pub(crate) fn under(&self, top: usize, inside: impl Fn(&str) -> Vec<String>) -> Vec<bool> {
        let mut seen = vec![false; self.of.len()];
        let mut read = std::collections::HashSet::new();
        let mut left = vec![top];
        while let Some(at) = left.pop() {
            let mut add = |place: usize| {
                if let Some(seen) = seen.get_mut(place)
                    && !*seen
                {
                    *seen = true;
                    left.push(place);
                }
            };
            self.of
                .get(at)
                .into_iter()
                .flatten()
                .for_each(|&it| add(it));
            match self.cites.get(at) {
                Some(Some(Cites::Element(place))) => add(*place),
                Some(Some(Cites::Module(module))) if read.insert(module.as_str()) => {
                    for id in inside(module) {
                        let held = self.held.get(&id);
                        held.into_iter().flatten().for_each(|&it| add(it));
                    }
                }
                _ => {}
            }
        }
        seen.truncate(self.elements);
        // A circle leads back to it.
        if let Some(top) = seen.get_mut(top) {
            *top = false;
        }
        seen
    }

    /// The place of each element in the order the argument is read: each
    /// before what stands below it.
    pub(crate) fn order(&self) -> Vec<usize> {
        let mut order = vec![usize::MAX; self.elements];
        let mut next = 0;
        let is_top = |place: &usize| self.has_above.get(*place) == Some(&false);
        let tops = (0..self.elements).filter(is_top);
        // Those of a circle no top leads to come last.
        for top in tops.chain(0..self.elements) {
            let mut seen_lines = std::collections::HashSet::new();
            let mut left = vec![top];
            while let Some(at) = left.pop() {
                match order.get_mut(at) {
                    Some(place) if *place == usize::MAX => {
                        *place = next;
                        next += 1;
                    }
                    Some(_) => continue,
                    None if seen_lines.insert(at) => {}
                    None => continue,
                }
                left.extend(self.of.get(at).into_iter().flatten().rev());
            }
        }
        order
    }
}
