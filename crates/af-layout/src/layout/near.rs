//! What is near a point: nodes, lines and marks found by where they are, so
//! that placing a mark does not look at the whole diagram.

use crate::layout::acps::ACP_CLEAR;
use crate::layout::balls::BallPlaces;
use crate::model::{AcpMark, DiagramEdge, DiagramNode, Point, Rect, TextLine};
use crate::route::{self, Buckets};
use std::cell::Cell;

/// How an ACP's square is measured against the lines.
#[derive(Clone, Copy)]
pub(crate) enum SquareLines {
    /// On its own relationship's lines only, with this much around it clear
    /// of every other relationship's line, moved or not (#809).
    Alone(f32),
    /// As before #809: moved along its line, clear of every other line.
    Moved,
}

/// What an ACP's square and label keep clear of: the nodes, the lines
/// (`lines`, each edge's as [`crate::check()`] measures it), the ACPs placed
/// before it and the balls placed after it.
pub(crate) struct Taken<'a> {
    pub(crate) nodes: &'a [DiagramNode],
    pub(crate) edges: &'a [DiagramEdge],
    pub(crate) lines: &'a [Vec<Point>],
    pub(crate) balls: &'a BallPlaces,
    /// All of them by where they are, the ACPs placed so far included.
    pub(crate) near: &'a Nearby<'a>,
}

impl Taken<'_> {
    /// Whether `area` covers an ACP placed before or a ball; `elsewhere`
    /// than where it is drawn, also either place of a ball's label.
    pub(crate) fn over_mark(&self, area: &Rect, elsewhere: bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return self.balls.circles.iter().any(|ball| area.overlaps(ball))
                || (elsewhere && self.balls.labels.iter().any(|label| area.overlaps(label)))
                || self.edges.iter().flat_map(|edge| &edge.acps).any(|acp| {
                    area.overlaps(&acp.square) || area.overlaps(&acp.label.rough_box())
                });
        }
        let near = self.near;
        near.circles
            .any(area, |at| area.overlaps(&self.balls.circles[at]))
            || (elsewhere
                && near
                    .labels
                    .any(area, |at| area.overlaps(&self.balls.labels[at])))
            || near.acps.any(area, |at| area.overlaps(&near.acp_boxes[at]))
    }

    /// Whether `area` covers a node.
    pub(crate) fn covers_node(&self, area: &Rect) -> bool {
        self.near
            .nodes
            .any(area, |at| self.nodes[at].covered_by(area))
    }

    /// Whether a line runs inside `area`: of every edge but `except`.
    pub(crate) fn crossed(&self, area: &Rect, except: Option<usize>) -> bool {
        self.near.lines.any(area, |index| {
            Some(index) != except
                && self.edges[index].bounds.overlaps(area)
                && crate::check::crosses(&self.lines[index], area)
        })
    }

    /// Whether a line runs inside `area` of another relationship than the
    /// one `edges[own]` draws, whose lines a point's square marks together
    /// where they share a stem (#809).
    pub(crate) fn crossed_by_others(&self, area: &Rect, own: usize) -> bool {
        let relationship = &self.edges[own].relationship;
        self.near.lines.any(area, |index| {
            let edge = &self.edges[index];
            edge.relationship != *relationship
                && edge.bounds.overlaps(area)
                && crate::check::crosses(&self.lines[index], area)
        })
    }

    /// Whether an ACP's label, with [`ACP_CLEAR`] around it, crosses no
    /// line, its own included, unless `clear_of_lines` is false, and covers
    /// no node; and, without it, no ACP or ball; put `elsewhere` than where
    /// it is drawn, nor where a ball's label may go.
    pub(crate) fn label_clear(
        &self,
        label: &TextLine,
        elsewhere: bool,
        clear_of_lines: bool,
    ) -> bool {
        let rough = label.rough_box();
        let area = Rect {
            x: rough.x - ACP_CLEAR,
            y: rough.y - ACP_CLEAR,
            width: rough.width + 2.0 * ACP_CLEAR,
            height: rough.height + 2.0 * ACP_CLEAR,
        };
        // The points placed before on the label's own box: a second
        // point's label a line height below the first's is clear of it.
        !self.covers_node(&area)
            && !self.over_mark(&rough, elsewhere)
            && !(clear_of_lines && self.crossed(&area, None))
    }

    /// Whether an ACP's square on the line of `edges[own]` covers no ACP
    /// placed before it or ball; `moved` along its line from where it is
    /// drawn, no node and no place of a ball's label either; and is clear
    /// of the lines as `lines` measures it. Where lines from one node share
    /// a stem, a square on it would mark them all (#809).
    pub(crate) fn square_clear(
        &self,
        square: &Rect,
        own: usize,
        moved: bool,
        lines: SquareLines,
    ) -> bool {
        !self.over_mark(square, moved)
            && (!moved || !self.covers_node(square))
            && match lines {
                SquareLines::Alone(margin) => {
                    let area = Rect {
                        x: square.x - margin,
                        y: square.y - margin,
                        width: square.width + 2.0 * margin,
                        height: square.height + 2.0 * margin,
                    };
                    !self.crossed_by_others(&area, own)
                }
                SquareLines::Moved => !moved || !self.crossed(square, Some(own)),
            }
    }
}

/// What asking for the items near an area is counted as, beside the items it
/// gives: a place with nothing near takes time to try too, and a line past
/// thousands of rows has as many places.
const A_QUERY: usize = 4;

/// Boxes filed by where they are, so that a test of an area reads only the
/// items near it (#858). An item it does not give has a box that does not
/// meet the area, and a test that holds only where its item's box meets the
/// area does not hold for it: so a test over the items it gives answers as
/// one over every item, and every mark is placed where it was.
#[derive(Default)]
pub(crate) struct Near {
    pub(crate) index: Buckets,
    /// How many items were filed: their ids are `0..count`.
    pub(crate) count: usize,
    /// The ids a query gives, kept for the next.
    pub(crate) found: Cell<Vec<u32>>,
}

impl Near {
    pub(crate) fn of(boxes: impl IntoIterator<Item = Rect>) -> Self {
        let mut near = Near::default();
        for rect in boxes {
            near.push(route::corners(rect));
        }
        near
    }

    /// How much has been read since this was last asked.
    pub(crate) fn read(&self) -> usize {
        self.index.read.take()
    }

    /// The next item, by its least and greatest corners.
    pub(crate) fn push(&mut self, corners: (Point, Point)) {
        self.index.insert(self.count, corners);
        self.count += 1;
    }

    /// Whether `test` holds for an item, by its id, of those whose boxes
    /// may meet `area`; in `scan`, of every item.
    pub(crate) fn any(&self, area: &Rect, test: impl FnMut(usize) -> bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return (0..self.count).any(test);
        }
        let mut found = self.found.take();
        self.index.query(route::corners(*area), &mut found);
        let read = &self.index.read;
        read.set(read.get() + A_QUERY);
        let any = found.iter().map(|&id| id as usize).any(test);
        self.found.set(found);
        any
    }
}

/// The nodes, each by a box holding all that [`DiagramNode::covered_by`]
/// measures.
fn near_nodes(nodes: &[DiagramNode]) -> Near {
    Near::of(nodes.iter().map(|node| {
        node.shape
            .tabs()
            .iter()
            .fold(node.bounds.union(&node.shape.rect), |all, tab| {
                all.union(tab)
            })
    }))
}

/// The lines, each straight run filed by its box: a line runs inside an
/// area ([`crate::check::crosses`]) only where one of its runs' boxes meets
/// it.
pub(crate) struct NearLines {
    runs: Near,
    /// The line each run is of, in order.
    line: Vec<usize>,
    /// How many lines.
    count: usize,
}

impl NearLines {
    pub(crate) fn of<'p>(lines: impl IntoIterator<Item = &'p [Point]>) -> Self {
        let mut near = NearLines {
            runs: Near::default(),
            line: Vec::new(),
            count: 0,
        };
        for (index, line) in lines.into_iter().enumerate() {
            for pair in line.windows(2) {
                near.runs.push(route::bounds(pair[0], pair[1]));
                near.line.push(index);
            }
            near.count = index + 1;
        }
        near
    }

    /// Whether `test` holds for a line, by its index, of those with a run
    /// whose box may meet `area`, each once; in `scan`, of every line.
    pub(crate) fn any(&self, area: &Rect, mut test: impl FnMut(usize) -> bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return (0..self.count).any(test);
        }
        // The runs come in order, so a line's are together.
        let mut last = None;
        self.runs.any(area, |run| {
            let line = self.line[run];
            last != Some(line) && {
                last = Some(line);
                test(line)
            }
        })
    }
}

/// Every line, as [`crate::check()`] measures it, and the lines and the
/// nodes by where each is: what the marks are placed clear of (#858).
pub(crate) struct Around {
    pub(crate) lines: Vec<Vec<Point>>,
    pub(crate) nodes: Near,
    pub(crate) runs: NearLines,
}

impl Around {
    pub(crate) fn new(nodes: &[DiagramNode], edges: &[DiagramEdge]) -> Self {
        let lines: Vec<Vec<Point>> = edges.iter().map(crate::check::line).collect();
        let runs = NearLines::of(lines.iter().map(Vec::as_slice));
        Around {
            lines,
            nodes: near_nodes(nodes),
            runs,
        }
    }

    /// How much has been read of both since this was last asked.
    pub(crate) fn read(&self) -> usize {
        self.nodes.read() + self.runs.runs.read()
    }
}

/// What an ACP's square and label are tested against ([`Taken`]), by where
/// each is (#858).
pub(crate) struct Nearby<'a> {
    pub(crate) nodes: &'a Near,
    pub(crate) lines: &'a NearLines,
    pub(crate) circles: Near,
    pub(crate) labels: Near,
    /// The square and the label of each ACP placed.
    pub(crate) acps: Near,
    pub(crate) acp_boxes: Vec<Rect>,
}

impl<'a> Nearby<'a> {
    pub(crate) fn new(around: &'a Around, edges: &[DiagramEdge], balls: &BallPlaces) -> Self {
        let mut near = Nearby {
            nodes: &around.nodes,
            lines: &around.runs,
            circles: Near::of(balls.circles.iter().copied()),
            labels: Near::of(balls.labels.iter().copied()),
            acps: Near::default(),
            acp_boxes: Vec::new(),
        };
        for acp in edges.iter().flat_map(|edge| &edge.acps) {
            near.placed(acp);
        }
        near
    }

    /// How much has been read of all of them since this was last asked.
    pub(crate) fn read(&self) -> usize {
        [
            self.nodes,
            &self.lines.runs,
            &self.circles,
            &self.labels,
            &self.acps,
        ]
        .into_iter()
        .map(Near::read)
        .sum()
    }

    /// An ACP placed, which those placed after it keep clear of.
    pub(crate) fn placed(&mut self, acp: &AcpMark) {
        for rect in [acp.square, acp.label.rough_box()] {
            self.acps.push(route::corners(rect));
            self.acp_boxes.push(rect);
        }
    }
}

/// The marks placed as before #858, every item read for every place
/// tried: the reference the index is compared with, the whole layout laid
/// out both ways.
#[cfg(test)]
pub(crate) mod scan {
    use std::cell::Cell;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether every item is read.
    pub(super) fn on() -> bool {
        ON.with(Cell::get)
    }

    /// Runs `f` with every item read.
    pub(crate) fn with<T>(f: impl FnOnce() -> T) -> T {
        struct Off;
        impl Drop for Off {
            fn drop(&mut self) {
                ON.with(|on| on.set(false));
            }
        }
        ON.with(|on| on.set(true));
        let _off = Off;
        f()
    }
}
