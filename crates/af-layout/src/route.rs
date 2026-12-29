//! Routing a line around the nodes: for a relationship that placed no node
//! (a second parent, the edge that closes a cycle, a context of two nodes),
//! whose line the placement does not give.
//!
//! The line runs across and down only, keeps [`CLEARANCE`] from every node,
//! and turns as seldom as it can: a shortest path, with each turn costed,
//! over the lines that run along the nodes' sides and between them. Its
//! corners are rounded. It leaves and enters a node at a port: a point on the
//! outline with the direction the line runs there.

use std::cell::{Cell, OnceCell};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use crate::model::{Point, Rect, Shape};
use crate::work::Work;

/// Kept between a routed line and every node's drawn bounds, beside it.
pub(crate) const CLEARANCE: f32 = 14.0;
/// The same above and below a node: a line across runs nearer the middle of
/// the band between two rows than the nodes' edges, where lines leave and
/// enter them.
pub(crate) const CLEARANCE_Y: f32 = 20.0;
/// The most points a routing grid may have: its search must stay small
/// enough for the browser, where the core runs as WebAssembly.
const MAX_GRID: usize = 200_000;
/// What a turn costs, in px of length.
const TURN: f32 = 48.0;
/// What running along a line from another node costs, per px: lines that
/// share a run cannot be told apart.
const SHARED: f32 = 6.0;
/// What running down another node's column costs, per px: the line would be
/// taken for one of that node's own.
const ZONED: f32 = 10.0;
/// The radius of a rounded corner, at most.
const CORNER: f32 = 8.0;
/// Points a rounded corner is drawn with.
const CORNER_STEPS: usize = 4;

/// A direction a line runs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn index(self) -> usize {
        match self {
            Dir::Up => 0,
            Dir::Down => 1,
            Dir::Left => 2,
            Dir::Right => 3,
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    fn vector(self) -> (f32, f32) {
        match self {
            Dir::Up => (0.0, -1.0),
            Dir::Down => (0.0, 1.0),
            Dir::Left => (-1.0, 0.0),
            Dir::Right => (1.0, 0.0),
        }
    }
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

/// Where a line may leave or enter: a point, the direction away from what it
/// is on, how much choosing it costs, and the box the line must first clear.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Port {
    pub at: Point,
    /// Away from the node: the way a line leaves, and the opposite of the
    /// way it enters.
    pub out: Dir,
    pub cost: f32,
    /// What the line must be clear of before it may turn: the node's bounds
    /// with the clearance, or a point's small box.
    pub clear: Rect,
}

/// Whether `point` is inside `shape`, by the ray from its centre.
fn inside(shape: &Shape, point: Point) -> bool {
    let c = shape.rect.centre();
    let (dx, dy) = (point.x - c.x, point.y - c.y);
    let on = shape.outline_point(dx, dy);
    dx.hypot(dy) <= (on.x - c.x).hypot(on.y - c.y)
}

/// The port on `shape`'s side `out`, `offset` px from the middle of that side
/// along it: where a line running towards the shape along that offset first
/// meets its outline.
pub(crate) fn port(shape: &Shape, bounds: Rect, out: Dir, offset: f32, cost: f32) -> Port {
    let c = shape.rect.centre();
    let (vx, vy) = out.vector();
    // Along the side: across for Up and Down, down for Left and Right.
    let (ax, ay) = (vy.abs(), vx.abs());
    let base = Point {
        x: c.x + ax * offset,
        y: c.y + ay * offset,
    };
    // From outside the shape in to the line through the centre.
    let far = shape.rect.width + shape.rect.height;
    let (mut outer, mut inner) = (far, 0.0f32);
    let at = |t: f32| Point {
        x: base.x + vx * t,
        y: base.y + vy * t,
    };
    if inside(shape, at(0.0)) {
        for _ in 0..24 {
            let middle = (outer + inner) / 2.0;
            if inside(shape, at(middle)) {
                inner = middle;
            } else {
                outer = middle;
            }
        }
    } else {
        // The offset misses the shape: the side's middle instead.
        return port(shape, bounds, out, 0.0, cost);
    }
    Port {
        at: at(outer),
        out,
        cost,
        clear: keep_clear(bounds),
    }
}

/// A port at a point that is not on a node: the line comes to it from `out`.
pub(crate) fn point_port(at: Point, out: Dir, cost: f32) -> Port {
    Port {
        at,
        out,
        cost,
        clear: inflate(
            Rect {
                x: at.x,
                y: at.y,
                width: 0.0,
                height: 0.0,
            },
            CLEARANCE,
        ),
    }
}

pub(crate) fn inflate(rect: Rect, by: f32) -> Rect {
    inflate_xy(rect, by, by)
}

/// A node's bounds with the clearance a routed line keeps from it.
fn keep_clear(rect: Rect) -> Rect {
    inflate_xy(rect, CLEARANCE, CLEARANCE_Y)
}

fn inflate_xy(rect: Rect, x: f32, y: f32) -> Rect {
    Rect {
        x: rect.x - x,
        y: rect.y - y,
        width: rect.width + 2.0 * x,
        height: rect.height + 2.0 * y,
    }
}

/// Where a line from `port` has cleared what the port is on.
fn stub(port: &Port) -> Point {
    let c = port.clear;
    match port.out {
        Dir::Up => Point {
            x: port.at.x,
            y: c.y - 1.0,
        },
        Dir::Down => Point {
            x: port.at.x,
            y: c.bottom() + 1.0,
        },
        Dir::Left => Point {
            x: c.x - 1.0,
            y: port.at.y,
        },
        Dir::Right => Point {
            x: c.right() + 1.0,
            y: port.at.y,
        },
    }
}

/// A run of a line already routed, which a line from another node should not
/// share. Lines from one node may: they fan out from one place.
#[derive(Clone, Copy, Debug)]
struct Run {
    a: Point,
    b: Point,
    /// The node the line leaves.
    from: usize,
}

/// What a routed line goes around: every node's drawn bounds with the
/// clearance kept from it, in the order of the nodes, reckoned once for
/// every line a layout routes.
pub(crate) struct Obstacles(Vec<Rect>);

impl Obstacles {
    /// The obstacles of nodes drawn within `bounds`.
    pub(crate) fn new(bounds: &[Rect]) -> Self {
        Obstacles(bounds.iter().map(|r| keep_clear(*r)).collect())
    }

    /// The obstacles that share any area with `window`, in order. Read one
    /// by one: an index of them costs more to make, at 5,000 nodes, than
    /// this costs for every line of a layout.
    fn within(&self, window: Rect) -> Vec<Rect> {
        self.0
            .iter()
            .copied()
            .filter(|r| r.overlaps(&window))
            .collect()
    }
}

/// The runs of the lines already drawn, in the order they were drawn, with
/// an index of where each is, so that a step of the search reads only the
/// runs near it (H6). The index is made when a line is first routed, so a
/// diagram that routes none does not pay for it.
pub(crate) struct Runs<'w> {
    list: Vec<Run>,
    index: Buckets,
    /// How many of `list` are in `index`.
    indexed: usize,
    /// What routing may still do, over all of a layout's passes.
    work: &'w Work<'w>,
}

impl<'w> Runs<'w> {
    pub(crate) fn new(work: &'w Work<'w>) -> Self {
        Runs {
            list: Vec::new(),
            index: Buckets::default(),
            indexed: 0,
            work,
        }
    }

    fn push(&mut self, run: Run) {
        self.list.push(run);
    }

    /// Every run in the index.
    fn index(&mut self) {
        for (id, run) in self.list.iter().enumerate().skip(self.indexed) {
            self.index.insert(id, bounds(run.a, run.b));
        }
        self.indexed = self.list.len();
    }

    /// The straight runs of a line already drawn that leaves the node
    /// `from`, for the lines routed after it to keep off.
    pub(crate) fn extend(&mut self, path: &[Point], from: usize) {
        for pair in path.windows(2) {
            self.push(Run {
                a: pair[0],
                b: pair[1],
                from,
            });
        }
    }
}

/// The columns where other lines leave and enter nodes, which a routed line
/// keeps out of where it can: one under each node (`below`, in the order of
/// the nodes) and one over each (`above`), with an index of where each is.
pub(crate) struct Zones {
    /// `below`, then `above`.
    list: Vec<Rect>,
    /// How many of `list` are `below`.
    below: usize,
    /// Made when a line is first routed.
    index: OnceCell<Buckets>,
}

impl Zones {
    pub(crate) fn new(below: Vec<Rect>, above: Vec<Rect>) -> Self {
        let count = below.len();
        let mut list = below;
        list.extend(above);
        Zones {
            list,
            below: count,
            index: OnceCell::new(),
        }
    }

    fn index(&self) -> &Buckets {
        self.index
            .get_or_init(|| Buckets::of(self.list.iter().copied()))
    }

    /// Whether the zone `id` is kept out of by a line from the node `from`:
    /// every zone but the column under `from` itself, where its own lines
    /// leave.
    fn applies(&self, id: usize, from: usize) -> bool {
        !(id < self.below && id == from)
    }
}

/// What the index of [`Buckets`] pads every box by, in px: more than the
/// 2 px within which [`shared`] counts a run as along another, so that every
/// run or zone that could add to a step's cost is found by its box.
const PAD: f32 = 4.0;
/// The side of a cell of the index, in px.
const CELL: f32 = 64.0;
/// The most cells one box is filed under; one larger is read by every
/// query.
const MAX_CELLS: i64 = 4_096;
/// How many cells all the boxes are filed under, after which a box is read by
/// every query unless it is under [`FEW_CELLS`]: tens of thousands of long
/// lines, each under thousands, would take gigabytes.
const FILED_MAX: i64 = 20_000_000;
const FEW_CELLS: i64 = 16;

/// The smallest box holding `a` and `b`, as its least and greatest corners.
pub(crate) fn bounds(a: Point, b: Point) -> (Point, Point) {
    (
        Point {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        },
        Point {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        },
    )
}

/// A rectangle as its least and greatest corners.
pub(crate) fn corners(rect: Rect) -> (Point, Point) {
    (
        Point {
            x: rect.x,
            y: rect.y,
        },
        Point {
            x: rect.right(),
            y: rect.bottom(),
        },
    )
}

/// The cells from `lo` to `hi` along one axis, or None when either is not
/// finite.
fn cells(lo: f32, hi: f32) -> Option<(i64, i64)> {
    if !(lo.is_finite() && hi.is_finite()) {
        return None;
    }
    // Monotonic, so a point in two boxes is in a cell both are filed under.
    Some((
        i64::from((lo / CELL).floor() as i32),
        i64::from((hi / CELL).floor() as i32),
    ))
}

/// Hashes a cell's coordinates: a multiply and a rotate per coordinate, as
/// rustc's own hasher does, far quicker than the default for keys that are
/// never chosen by anyone outside.
#[derive(Default)]
struct CellHasher(u64);

impl Hasher for CellHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u64(u64::from(byte));
        }
    }

    fn write_i32(&mut self, value: i32) {
        self.write_u64(u64::from(value as u32));
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

/// Whether the cells from `x0` to `x1` across and `y0` to `y1` down are few
/// enough to file a box under or look it up in, one by one.
fn within_cells(x0: i64, x1: i64, y0: i64, y1: i64) -> bool {
    (x1 - x0 + 1)
        .checked_mul(y1 - y0 + 1)
        .is_some_and(|count| count <= MAX_CELLS)
}

/// Boxes, by id, filed under the cells of a uniform grid they cover, padded
/// by [`PAD`]. A query gives every id whose box meets the box asked about,
/// and perhaps some more, in ascending order: the order the ids were given
/// in, so that sums over them add in the same order as over the whole list.
/// The layout files the marks' surroundings in it too (#858).
#[derive(Default)]
pub(crate) struct Buckets {
    cells: HashMap<(i32, i32), Vec<u32>, BuildHasherDefault<CellHasher>>,
    /// Boxes too large, or not finite: read by every query.
    everywhere: Vec<u32>,
    /// How many cells the boxes are filed under, each box's counted.
    filed: i64,
    /// How many ids were filed.
    count: usize,
    /// How many cells and ids the queries have read, until it is taken.
    pub(crate) read: Cell<usize>,
}

impl Buckets {
    /// Rectangles filed by their place in the list.
    fn of(rects: impl Iterator<Item = Rect>) -> Self {
        let mut index = Buckets::default();
        for (id, rect) in rects.enumerate() {
            index.insert(id, corners(rect));
        }
        index
    }

    pub(crate) fn insert(&mut self, id: usize, (lo, hi): (Point, Point)) {
        self.count = self.count.max(id + 1);
        let id = id as u32;
        let range = cells(lo.x - PAD, hi.x + PAD).zip(cells(lo.y - PAD, hi.y + PAD));
        match range {
            Some(((x0, x1), (y0, y1)))
                if within_cells(x0, x1, y0, y1)
                    && (self.filed < FILED_MAX || (x1 - x0 + 1) * (y1 - y0 + 1) <= FEW_CELLS) =>
            {
                self.filed += (x1 - x0 + 1) * (y1 - y0 + 1);
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        self.cells.entry((x as i32, y as i32)).or_default().push(id);
                    }
                }
            }
            _ => self.everywhere.push(id),
        }
    }

    /// The ids whose boxes may meet the box from `lo` to `hi`, ascending,
    /// into `out`.
    pub(crate) fn query(&self, (lo, hi): (Point, Point), out: &mut Vec<u32>) {
        out.clear();
        match cells(lo.x, hi.x).zip(cells(lo.y, hi.y)) {
            Some(((x0, x1), (y0, y1))) if within_cells(x0, x1, y0, y1) => {
                out.extend_from_slice(&self.everywhere);
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        if let Some(ids) = self.cells.get(&(x as i32, y as i32)) {
                            out.extend_from_slice(ids);
                        }
                    }
                }
                let looked = (x1 - x0 + 1) * (y1 - y0 + 1);
                self.read.set(self.read.get() + looked as usize + out.len());
                out.sort_unstable();
                out.dedup();
            }
            // Too large a box to look up cell by cell: every id.
            _ => {
                self.read.set(self.read.get() + self.count);
                out.extend(0..self.count as u32);
            }
        }
    }
}

/// Coordinates, sorted, with those within a hundredth of a px merged.
struct Axis(Vec<f32>);

impl Axis {
    fn new(mut values: Vec<f32>) -> Self {
        values.sort_by(f32::total_cmp);
        values.dedup_by(|b, a| (*b - *a).abs() < 0.01);
        Axis(values)
    }

    /// The index of the coordinate at `value`, which must be one.
    fn at(&self, value: f32) -> usize {
        let i = self.0.partition_point(|v| *v < value - 0.01);
        i.min(self.0.len().saturating_sub(1))
    }
}

/// The routing grid over a window of the diagram.
struct Grid {
    xs: Axis,
    ys: Axis,
    /// Per point (x index × ys + y index): inside an obstacle.
    point: Vec<bool>,
    /// The run from a point to the next one right.
    right: Vec<bool>,
    /// The run from a point to the next one down.
    down: Vec<bool>,
}

impl Grid {
    /// The grid, or None when it would have more than [`MAX_GRID`] points
    /// even without the lines between obstacles.
    fn new(window: Rect, obstacles: &Obstacles, ports: &[(Point, Point)]) -> Option<Self> {
        let mut xs = vec![window.x, window.right()];
        let mut ys = vec![window.y, window.bottom()];
        let kept = obstacles.within(window);
        // An obstacle's edges, but only within the window: past it are nodes
        // that are not obstacles here, which a grid line there could cross.
        for r in &kept {
            xs.extend([r.x.max(window.x), r.right().min(window.right())]);
            ys.extend([r.y.max(window.y), r.bottom().min(window.bottom())]);
        }
        // Between neighbouring obstacles, across: a line in the middle of
        // the band between two rows. Not down the middle of a gap between
        // two nodes, which is where the line into their parent comes down.
        let mut mids_y = Vec::new();
        {
            let mut sorted = ys.clone();
            sorted.sort_by(f32::total_cmp);
            for pair in sorted.windows(2) {
                if pair[1] - pair[0] > 1.0 {
                    mids_y.push((pair[0] + pair[1]) / 2.0);
                }
            }
        }
        for (a, b) in ports {
            xs.extend([a.x, b.x]);
            ys.extend([a.y, b.y]);
        }
        let plain = (Axis::new(xs.clone()), Axis::new(ys.clone()));
        ys.extend(mids_y);
        let (xs, ys) = {
            let with_gaps = (Axis::new(xs), Axis::new(ys));
            if with_gaps.0.0.len() * with_gaps.1.0.len() <= MAX_GRID {
                with_gaps
            } else if plain.0.0.len() * plain.1.0.len() <= MAX_GRID {
                plain
            } else {
                return None;
            }
        };
        let (w, h) = (xs.0.len(), ys.0.len());
        let mut grid = Grid {
            point: vec![false; w * h],
            right: vec![false; w * h],
            down: vec![false; w * h],
            xs,
            ys,
        };
        for r in &kept {
            let (a, b) = (grid.xs.at(r.x), grid.xs.at(r.right()));
            let (c, d) = (grid.ys.at(r.y), grid.ys.at(r.bottom()));
            for i in a..=b {
                for j in c..=d {
                    let k = i * h + j;
                    let inside_x = i > a && i < b;
                    let inside_y = j > c && j < d;
                    if inside_x && inside_y {
                        grid.point[k] = true;
                    }
                    if i < b && inside_y {
                        grid.right[k] = true;
                    }
                    if j < d && inside_x {
                        grid.down[k] = true;
                    }
                }
            }
        }
        Some(grid)
    }

    fn width(&self) -> usize {
        self.xs.0.len()
    }

    fn height(&self) -> usize {
        self.ys.0.len()
    }

    fn point(&self, k: usize) -> Point {
        let h = self.height();
        Point {
            x: self.xs.0[k / h],
            y: self.ys.0[k % h],
        }
    }

    /// The next point in `dir`, if the run there is free.
    fn step(&self, k: usize, dir: Dir) -> Option<usize> {
        let h = self.height();
        let (i, j) = (k / h, k % h);
        let next = match dir {
            Dir::Up if j > 0 && !self.down[k - 1] => k - 1,
            Dir::Down if j + 1 < h && !self.down[k] => k + 1,
            Dir::Left if i > 0 && !self.right[k - h] => k - h,
            Dir::Right if i + 1 < self.width() && !self.right[k] => k + h,
            _ => return None,
        };
        (!self.point[next]).then_some(next)
    }
}

/// How much of the run from `a` to `b` runs up or down inside a zone that
/// applies to a line from the node `from`. Only the zones the index finds
/// near the run are read, in their order: a zone it does not find adds
/// nothing, so the sum is the one over every zone, to the bit.
fn zoned(a: Point, b: Point, from: usize, zones: &Zones, near: &mut Vec<u32>) -> f32 {
    #[cfg(test)]
    if reference::on() {
        return reference::zoned(a, b, &zones.of(from));
    }
    if (a.x - b.x).abs() > 0.5 {
        return 0.0;
    }
    zones.index().query(bounds(a, b), near);
    let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
    near.iter()
        .map(|&id| id as usize)
        .filter(|&id| zones.applies(id, from))
        .map(|id| &zones.list[id])
        .filter(|zone| a.x > zone.x && a.x < zone.right())
        .map(|zone| (hi.min(zone.bottom()) - lo.max(zone.y)).max(0.0))
        .sum()
}

/// How much of the run from `a` to `b` lies along a line from another node.
/// Only the runs the index finds near it are read, in the order they were
/// drawn: a run it does not find adds nothing.
fn shared(a: Point, b: Point, from: usize, runs: &Runs<'_>, near: &mut Vec<u32>) -> f32 {
    #[cfg(test)]
    if reference::on() {
        return reference::shared(a, b, from, &runs.list);
    }
    runs.index.query(bounds(a, b), near);
    let mut length = 0.0;
    for run in near
        .iter()
        .map(|&id| &runs.list[id as usize])
        .filter(|run| run.from != from)
    {
        if (a.y - b.y).abs() < 0.5 && (run.a.y - run.b.y).abs() < 0.5 && (a.y - run.a.y).abs() < 2.0
        {
            let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
            let (rlo, rhi) = (run.a.x.min(run.b.x), run.a.x.max(run.b.x));
            length += (hi.min(rhi) - lo.max(rlo)).max(0.0);
        } else if (a.x - b.x).abs() < 0.5
            && (run.a.x - run.b.x).abs() < 0.5
            && (a.x - run.a.x).abs() < 2.0
        {
            let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
            let (rlo, rhi) = (run.a.y.min(run.b.y), run.a.y.max(run.b.y));
            length += (hi.min(rhi) - lo.max(rlo)).max(0.0);
        }
    }
    length
}

/// The cheapest line from one of `starts` to one of `ends` around
/// `obstacles`, in a window around its
/// ends first and the whole `area` after. It keeps out of `zones` where it
/// can: the columns where other lines leave and enter nodes. The line is the points from the start
/// port to the end port, its corners rounded; `runs` gets its straight runs.
pub(crate) fn route(
    from: usize,
    starts: &[Port],
    ends: &[Port],
    obstacles: &Obstacles,
    zones: &Zones,
    area: Rect,
    runs: &mut Runs<'_>,
) -> Option<Vec<Point>> {
    // Every node's box is read for each window tried.
    if !runs.work.spend(obstacles.0.len()) {
        return None;
    }
    runs.index();
    let ports: Vec<(Point, Point)> = starts
        .iter()
        .chain(ends)
        .map(|port| (port.at, stub(port)))
        .collect();
    let span = ports.iter().fold(None::<Rect>, |acc, (_, s)| {
        let r = Rect {
            x: s.x,
            y: s.y,
            width: 0.0,
            height: 0.0,
        };
        Some(acc.map_or(r, |a| a.union(&r)))
    })?;
    let whole = inflate(area, 4.0 * CLEARANCE).union(&inflate(span, 4.0 * CLEARANCE));
    for margin in [160.0, 640.0, f32::INFINITY] {
        let window = if margin.is_finite() {
            inflate(span, margin)
        } else {
            whole
        };
        let request = Request {
            from,
            starts,
            ends,
            obstacles,
            zones,
            ports: &ports,
            runs,
        };
        if let Some(path) = search(&request, window) {
            runs.extend(&path, from);
            return Some(round(&path));
        }
        if !margin.is_finite() {
            break;
        }
    }
    None
}

/// One line to route: from which node, between which ports, around what.
struct Request<'a> {
    from: usize,
    starts: &'a [Port],
    ends: &'a [Port],
    obstacles: &'a Obstacles,
    zones: &'a Zones,
    /// Each port and where it has cleared its node.
    ports: &'a [(Point, Point)],
    runs: &'a Runs<'a>,
}

fn search(request: &Request<'_>, window: Rect) -> Option<Vec<Point>> {
    let Request {
        from: from_node,
        starts,
        ends,
        obstacles,
        zones,
        ports,
        runs,
    } = *request;
    let grid = Grid::new(window, obstacles, ports)?;
    let (w, h) = (grid.width(), grid.height());
    let index = |p: Point| grid.xs.at(p.x) * h + grid.ys.at(p.y);
    let goals: Vec<(usize, usize)> = ends
        .iter()
        .enumerate()
        .map(|(e, port)| (index(stub(port)), e))
        .collect();
    let estimate = |k: usize| {
        let p = grid.point(k);
        goals
            .iter()
            .map(|(g, _)| {
                let q = grid.point(*g);
                (p.x - q.x).abs() + (p.y - q.y).abs()
            })
            .fold(f32::INFINITY, f32::min)
    };
    // Four states for each point, each with what is known of it.
    if !runs.work.spend(8 * w * h) {
        return None;
    }
    let states = w * h * 4;
    let mut best = vec![f32::INFINITY; states];
    let mut from: Vec<u32> = vec![u32::MAX; states];
    let mut origin: Vec<u16> = vec![u16::MAX; states];
    // Each step's cost along other lines and down columns, by the point it
    // leaves and its direction: not yet reckoned while NaN.
    let mut steps: Vec<(f32, f32)> = vec![(f32::NAN, f32::NAN); states];
    let mut heap = BinaryHeap::new();
    let key = |cost: f32| (cost * 16.0).round() as i64;
    for (s, port) in starts.iter().enumerate() {
        let k = index(stub(port));
        if grid.point[k] {
            continue;
        }
        let state = k * 4 + port.out.index();
        let length = (port.at.x - stub(port).x).abs() + (port.at.y - stub(port).y).abs();
        let cost = port.cost + length;
        if cost < best[state] {
            best[state] = cost;
            origin[state] = s as u16;
            heap.push(Reverse((key(cost + estimate(k)), state)));
        }
    }
    let mut found: Option<(usize, usize, f32)> = None;
    // The ids the index finds near a step, reused from step to step.
    let mut near = Vec::new();
    while let Some(Reverse((_, state))) = heap.pop() {
        if !runs.work.spend(1) {
            return None;
        }
        let (k, dir) = (state / 4, DIRS[state % 4]);
        let cost = best[state];
        if let Some((_, _, bound)) = found
            && cost + estimate(k) >= bound
        {
            break;
        }
        for &(g, e) in &goals {
            if g == k {
                let port = &ends[e];
                let arrive = port.out.opposite();
                let total = cost
                    + port.cost
                    + if dir == arrive { 0.0 } else { TURN }
                    + (port.at.x - stub(port).x).abs()
                    + (port.at.y - stub(port).y).abs();
                if found.is_none_or(|(_, _, bound)| total < bound) {
                    found = Some((state, e, total));
                }
            }
        }
        for next_dir in DIRS {
            if next_dir == dir.opposite() {
                continue;
            }
            let Some(next) = grid.step(k, next_dir) else {
                continue;
            };
            let (a, b) = (grid.point(k), grid.point(next));
            let length = (a.x - b.x).abs() + (a.y - b.y).abs();
            let turn = if next_dir == dir { 0.0 } else { TURN };
            // What running along another line and down a column cost on
            // this step: the same each time the step is taken, from
            // whichever direction it is come to, so reckoned once.
            let (along, down) = {
                let known = &mut steps[k * 4 + next_dir.index()];
                if known.0.is_nan() {
                    let along = shared(a, b, from_node, runs, &mut near);
                    let down = zoned(a, b, from_node, zones, &mut near);
                    let read = runs.index.read.take() + zones.index().read.take();
                    runs.work.spend(read);
                    *known = (along, down);
                }
                *known
            };
            // The reference reckons every step afresh, as before (H6).
            #[cfg(test)]
            let (along, down) = if reference::on() {
                (
                    shared(a, b, from_node, runs, &mut near),
                    zoned(a, b, from_node, zones, &mut near),
                )
            } else {
                (along, down)
            };
            let next_cost = cost + length + turn + SHARED * along + ZONED * down;
            let next_state = next * 4 + next_dir.index();
            if next_cost < best[next_state] {
                best[next_state] = next_cost;
                from[next_state] = state as u32;
                origin[next_state] = origin[state];
                heap.push(Reverse((key(next_cost + estimate(next)), next_state)));
            }
        }
    }
    let (state, end, _) = found?;
    let mut points = vec![ends[end].at];
    let mut at = state;
    loop {
        points.push(grid.point(at / 4));
        if from[at] == u32::MAX {
            break;
        }
        at = from[at] as usize;
    }
    points.push(starts[usize::from(origin[state])].at);
    points.reverse();
    Some(simplify(points))
}

/// Without repeated points and points in the middle of a straight run.
fn simplify(points: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for p in points {
        if out
            .last()
            .is_some_and(|q| (q.x - p.x).abs() < 0.01 && (q.y - p.y).abs() < 0.01)
        {
            continue;
        }
        if out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            let straight = ((a.x - b.x).abs() < 0.01 && (b.x - p.x).abs() < 0.01)
                || ((a.y - b.y).abs() < 0.01 && (b.y - p.y).abs() < 0.01);
            if straight {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

/// The corners rounded. The last run keeps room for an arrowhead.
fn round(points: &[Point]) -> Vec<Point> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let length = |a: Point, b: Point| (b.x - a.x).hypot(b.y - a.y);
    let mut out = vec![points[0]];
    for i in 1..points.len() - 1 {
        let (a, p, b) = (points[i - 1], points[i], points[i + 1]);
        let (la, lb) = (length(a, p), length(p, b));
        let mut r = CORNER.min(la / 2.0).min(lb / 2.0);
        if i + 2 == points.len() {
            r = r.min((lb - crate::layout::ARROW_RUN).max(0.0));
        }
        if i == 1 {
            r = r.min(la / 2.0);
        }
        if r < 0.5 {
            out.push(p);
            continue;
        }
        let into = Point {
            x: p.x - (p.x - a.x) / la * r,
            y: p.y - (p.y - a.y) / la * r,
        };
        let away = Point {
            x: p.x + (b.x - p.x) / lb * r,
            y: p.y + (b.y - p.y) / lb * r,
        };
        out.push(into);
        for step in 1..=CORNER_STEPS {
            let t = step as f32 / CORNER_STEPS as f32;
            let u = 1.0 - t;
            out.push(Point {
                x: u * u * into.x + 2.0 * u * t * p.x + t * t * away.x,
                y: u * u * into.y + 2.0 * u * t * p.y + t * t * away.y,
            });
        }
    }
    out.push(points[points.len() - 1]);
    out
}

#[cfg(test)]
impl Zones {
    /// The zones that apply to a line from the node `from`, in order: what
    /// the layout handed the router before the index (H6).
    fn of(&self, from: usize) -> Vec<Rect> {
        (0..self.list.len())
            .filter(|&id| self.applies(id, from))
            .map(|id| self.list[id])
            .collect()
    }
}

/// The costs of a step as they were reckoned before the index (H6), every
/// run and every zone read at every step: the reference the indexed costs
/// are compared with, the whole layout laid out both ways.
#[cfg(test)]
pub(crate) mod reference {
    use std::cell::Cell;

    use super::{Point, Rect, Run};

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether the search reckons its steps' costs as before the index.
    pub(super) fn on() -> bool {
        ON.with(Cell::get)
    }

    /// Runs `f` with the costs reckoned as before the index.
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

    /// How much of the run from `a` to `b` runs up or down inside a zone.
    pub(super) fn zoned(a: Point, b: Point, zones: &[Rect]) -> f32 {
        if (a.x - b.x).abs() > 0.5 {
            return 0.0;
        }
        let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
        zones
            .iter()
            .filter(|zone| a.x > zone.x && a.x < zone.right())
            .map(|zone| (hi.min(zone.bottom()) - lo.max(zone.y)).max(0.0))
            .sum()
    }

    /// How much of the run from `a` to `b` lies along a line from another
    /// node.
    pub(super) fn shared(a: Point, b: Point, from: usize, runs: &[Run]) -> f32 {
        let mut length = 0.0;
        for run in runs.iter().filter(|run| run.from != from) {
            if (a.y - b.y).abs() < 0.5
                && (run.a.y - run.b.y).abs() < 0.5
                && (a.y - run.a.y).abs() < 2.0
            {
                let (lo, hi) = (a.x.min(b.x), a.x.max(b.x));
                let (rlo, rhi) = (run.a.x.min(run.b.x), run.a.x.max(run.b.x));
                length += (hi.min(rhi) - lo.max(rlo)).max(0.0);
            } else if (a.x - b.x).abs() < 0.5
                && (run.a.x - run.b.x).abs() < 0.5
                && (a.x - run.a.x).abs() < 2.0
            {
                let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
                let (rlo, rhi) = (run.a.y.min(run.b.y), run.a.y.max(run.b.y));
                length += (hi.min(rhi) - lo.max(rlo)).max(0.0);
            }
        }
        length
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use af_gsn::view::{View, view};
    use sacm::xmi::{self, Mode, ReadOptions};

    use super::{Buckets, Point, bounds, reference};
    use crate::{Engine, Fonts, Style};

    fn testdata(path: &str) -> Vec<u8> {
        let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    }

    fn engine() -> Engine {
        match Fonts::new(
            testdata("fonts/IBMPlexSans-Regular.ttf"),
            testdata("fonts/IBMPlexSans-SemiBold.ttf"),
            testdata("fonts/AFTestSansJP-Regular.ttf"),
            testdata("fonts/AFTestSansJP-SemiBold.ttf"),
            testdata("fonts/IBMPlexMono-Regular.ttf"),
        ) {
            Ok(fonts) => Engine::new(fonts, Style::default()),
            Err(error) => panic!("setup: {error:?}"),
        }
    }

    fn read(bytes: &[u8], language: &str) -> View {
        match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
            Ok(output) => view(output.document(), language),
            Err(error) => panic!("setup: {error:?}"),
        }
    }

    /// The diagram as text: `Debug` writes each coordinate as the shortest
    /// decimal that reads back as the same `f32`, so two texts are equal
    /// only when every point is the same to the bit.
    fn drawn(view: &View) -> String {
        format!("{:?}", engine().layout(view))
    }

    /// Lays `view` out with the costs reckoned through the index and as
    /// before it, and asserts that both draw the same, to the bit.
    fn same_both_ways(name: &str, view: &View) {
        let indexed = drawn(view);
        let before = reference::with(|| drawn(view));
        assert!(
            indexed == before,
            "{name}: drawn otherwise through the index"
        );
    }

    /// A tree of `goals` Goals, three under each, a Solution under each
    /// leaf, a Context beside every fifth Goal, each fourth of them also
    /// context of the Goal after; and lines that place nothing: `near`
    /// Solutions each also under the Goal after its own, `far` each also
    /// under a Goal half the tree away, and a line that closes a cycle.
    fn generated(goals: usize, near: usize, far: usize) -> String {
        let mut body = String::new();
        let element = |body: &mut String, kind: &str, id: &str, extra: &str| {
            let _ = write!(
                body,
                r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{extra}><name content="{id}"/><description xmi:id="d_{id}"><content><value lang="en" content="What {id} says, at some length so that it wraps."/></content></description></argumentElement>"#
            );
        };
        let mut relationship = 0;
        let mut relate = |body: &mut String, kind: &str, source: &str, target: &str| {
            relationship += 1;
            let _ = write!(
                body,
                r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="r{relationship}" source="{source}" target="{target}"><name content="r{relationship}"/></argumentElement>"#
            );
        };
        let leaf = |i: usize| 3 * i + 1 >= goals;
        for i in 0..goals {
            element(&mut body, "Claim", &format!("G{i}"), "");
            if i > 0 {
                relate(
                    &mut body,
                    "AssertedInference",
                    &format!("G{i}"),
                    &format!("G{}", (i - 1) / 3),
                );
            }
            if i % 5 == 0 {
                element(&mut body, "ArtifactReference", &format!("C{i}"), "");
                relate(
                    &mut body,
                    "AssertedContext",
                    &format!("C{i}"),
                    &format!("G{i}"),
                );
                if i % 20 == 0 && i + 1 < goals {
                    relate(
                        &mut body,
                        "AssertedContext",
                        &format!("C{i}"),
                        &format!("G{}", i + 1),
                    );
                }
            }
        }
        let leaves: Vec<usize> = (0..goals).filter(|&i| leaf(i)).collect();
        for &i in &leaves {
            element(&mut body, "ArtifactReference", &format!("Sn{i}"), "");
            relate(
                &mut body,
                "AssertedEvidence",
                &format!("Sn{i}"),
                &format!("G{i}"),
            );
        }
        for k in 0..near {
            let i = leaves[k * leaves.len() / near];
            relate(
                &mut body,
                "AssertedEvidence",
                &format!("Sn{i}"),
                &format!("G{}", (i + 1) % goals),
            );
        }
        for k in 0..far {
            let i = leaves[k * leaves.len() / far.max(1)];
            relate(
                &mut body,
                "AssertedEvidence",
                &format!("Sn{i}"),
                &format!("G{}", (i + goals / 2) % goals),
            );
        }
        relate(
            &mut body,
            "AssertedInference",
            "G0",
            &format!("G{}", goals - 1),
        );
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage>
</sacm:AssuranceCasePackage>"#
        )
    }

    #[test]
    fn every_sample_is_drawn_through_the_index_as_before_it() {
        // H6: the index only skips runs and zones that add nothing to a
        // step's cost, so every line is where it was, to the bit.
        let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".sacm.xmi"))
            .collect();
        names.sort();
        assert!(names.len() >= 20, "setup: {names:?}");
        for name in names {
            let language = if name.contains("-ja") || name.contains("japanese") {
                "ja"
            } else {
                "en"
            };
            same_both_ways(&name, &read(&testdata(&format!("sacm/{name}")), language));
        }
    }

    #[test]
    fn a_layout_routes_no_more_lines_once_its_work_is_spent() {
        let at = |x: f32, y: f32| super::Rect {
            x,
            y,
            width: 80.0,
            height: 40.0,
        };
        let bounds: Vec<super::Rect> = (0..40)
            .map(|i| at((i % 8) as f32 * 120.0, (i / 8) as f32 * 120.0))
            .collect();
        let obstacles = super::Obstacles::new(&bounds);
        let zones = super::Zones::new(Vec::new(), Vec::new());
        let area = bounds
            .iter()
            .copied()
            .reduce(|a, b| a.union(&b))
            .unwrap_or(bounds[0]);
        let port = |rect: super::Rect, out: super::Dir, y: f32| {
            let x = rect.centre().x;
            super::point_port(super::Point { x, y }, out, 0.0)
        };
        let route = |runs: &mut super::Runs<'_>| {
            super::route(
                0,
                &[port(bounds[0], super::Dir::Down, bounds[0].bottom() + 40.0)],
                &[port(bounds[39], super::Dir::Up, bounds[39].y - 40.0)],
                &obstacles,
                &zones,
                area,
                runs,
            )
        };
        let enough = super::Work::new(1_000_000);
        assert!(route(&mut super::Runs::new(&enough)).is_some());
        let one = enough.spent();
        assert!(one > 0 && one < 1_000_000, "{one}");
        // Room for one line and not for two: the second stops as it is spent,
        // and one after it does nothing, in this pass and in the next.
        let little = super::Work::new(one + one / 2);
        let mut runs = super::Runs::new(&little);
        assert!(route(&mut runs).is_some());
        assert!(route(&mut runs).is_none());
        let spent = little.spent();
        assert!(
            spent > one + one / 2 && spent < 3 * one,
            "{spent} after {one}"
        );
        assert!(route(&mut runs).is_none());
        assert!(route(&mut super::Runs::new(&little)).is_none());
        assert_eq!(little.spent(), spent);
    }

    #[test]
    fn many_second_parents_are_drawn_through_the_index_as_before_it() {
        // Lines to a second parent beside the first and half the diagram
        // away, contexts of two Goals and a cycle's closing line, each
        // routed after many others: the case of H6, small enough for a
        // test build.
        let view = read(generated(160, 32, 3).as_bytes(), "en");
        let routed = view.edges.len() - (view.nodes.len() - 1);
        assert!(routed >= 30, "setup: {routed} lines place nothing");
        same_both_ways("generated", &view);
    }

    #[test]
    fn the_index_finds_every_box_that_meets_the_one_asked_about() {
        // It may give more (a box in a cell the query reads, not meeting
        // it), never fewer, and in ascending order, without repeats.
        let p = |x: f32, y: f32| Point { x, y };
        let boxes = [
            bounds(p(0.0, 0.0), p(10.0, 0.0)),
            // Across many cells.
            bounds(p(-50_000.0, 100.0), p(50_000.0, 100.0)),
            // Too many cells to file: read by every query.
            bounds(p(-1e9, -1e9), p(1e9, 1e9)),
            bounds(p(63.9, 64.1), p(64.1, 200.0)),
            // Not finite: read by every query.
            (p(f32::NAN, 0.0), p(1.0, 1.0)),
            bounds(p(-200.0, -3.0), p(-130.0, -3.0)),
            bounds(p(-3.0, -3.0), p(-3.0, -3.0)),
            // So far apart that the count of its cells overflows: read by
            // every query.
            bounds(p(-1e12, -1e12), p(1e12, 1e12)),
        ];
        let mut buckets = Buckets::default();
        for (id, b) in boxes.iter().enumerate() {
            buckets.insert(id, *b);
        }
        let meets = |(lo, hi): (Point, Point), (blo, bhi): (Point, Point)| {
            !(blo.x - 3.9 > hi.x || bhi.x + 3.9 < lo.x || blo.y - 3.9 > hi.y || bhi.y + 3.9 < lo.y)
                || blo.x.is_nan()
        };
        let queries = [
            (p(5.0, 3.5), p(5.0, 3.9)),
            (p(64.0, 150.0), p(64.0, 160.0)),
            (p(-140.0, -6.0), p(-135.0, -6.0)),
            (p(30_000.0, 99.0), p(30_000.0, 101.0)),
            (p(0.0, -6.5), p(0.0, 2.0)),
            (p(-6.8, -1.0), p(-6.8, 1.0)),
            (p(1_000.0, 1_000.0), p(1_000.0, 1_100.0)),
            // Too large to look up cell by cell: every id.
            (p(-1e9, 0.0), p(1e9, 1e9)),
        ];
        let mut near = Vec::new();
        for query in queries {
            buckets.query(query, &mut near);
            for (id, b) in boxes.iter().enumerate() {
                if meets(query, *b) {
                    assert!(
                        near.contains(&(id as u32)),
                        "{query:?}: {id} not found in {near:?}"
                    );
                }
            }
            assert!(near.windows(2).all(|pair| pair[0] < pair[1]), "{near:?}");
        }
        buckets.query(queries[7], &mut near);
        assert_eq!(near, (0..boxes.len() as u32).collect::<Vec<_>>());
        buckets.query(queries[6], &mut near);
        assert_eq!(near, [2, 4, 7], "only those every query reads");
    }
}
