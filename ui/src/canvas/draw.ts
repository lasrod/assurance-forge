// Draws the render model on a Canvas 2D context. The geometry is the core's
// (af-layout); this only paints it. Lines keep 1 CSS px at every zoom, on
// whole device pixels where they are straight (#1090), and
// shapes, text and arrowheads scale (DATUM's rule for a diagram canvas).

import type {
  AcpMark, Cross, Diagram, DiagramEdge, DiagramNode, LinkMark, Point, Rect, TermMark } from '../core/Core';
import { clearOfText, insideClearance, outsetPolygon } from './outset';

export { outsetPolygon };

/**
 * The diagram's own colours (`--af-diagram-*` in app.css): a ground apart
 * from the panels' surfaces, with the nodes as paper on it.
 */
export interface Palette {
  /** The ground the diagram is on. */
  ground: string;
  /** The dots of the ground's grid. */
  grid: string;
  /** A node's fill. */
  fill: string;
  /** Outlines, connectors, arrowheads. */
  line: string;
  /** A node's text. */
  text: string;
  /** The identifier. */
  secondary: string;
  /** The module symbol's shade (GSN v3 Table 1:4-1). */
  module: string;
  /** The fill of the node under the pointer. */
  hover: string;
  /** The selected node's fill. */
  selectedFill: string;
  /** The selected node's outline, and a selected line. */
  selectedLine: string;
  /** Forced colours are on: the system's colours, no grid, problem marks outlined and the drag badge's outline heavier. */
  forced: boolean;
  /** A problem mark (PL4): its fill for an error and a warning, and the glyph on each. */
  error: string;
  onError: string;
  warning: string;
  onWarning: string;
  /** What the proposal open adds and changes (PP4): its outline and lines. */
  proposed: string;
  /** The nodes of the user's review request (DL16): their outline and tick. */
  requested: string;
  /** What Find found (FN14): the band about it. */
  found?: string;
  /** The ring around the keyboard's active node or line (#1293, #1291): DATUM's `focus.ring`. */
  focus?: string;
}

/**
 * What is selected and what is under the pointer: separate states (DATUM).
 * Each is a node's SACM id, or the key of one edge (`edgeKey`).
 */
export interface Marks {
  selected: string | null;
  hovered: string | null;
  /**
   * The nodes the Case Explorer's selected row names: an argument
   * interface's public elements in its module's diagram (#1309). They are
   * drawn in full and the rest faint, as a move's places are: the row is
   * the selection, so nothing is drawn selected, and no GSN notation added.
   */
  chosen?: ReadonlySet<string> | null;
  /** A move being chosen: the node to move, and the nodes it may go under. The rest is drawn faint. */
  move?: MoveMarks | null;
  /** What follows the pointer while a node is dragged: where the pointer is, in CSS px of the canvas, and what it says. */
  badge?: Badge | null;
  /**
   * Whether the terms the statements use are underlined (L5), and the use
   * under the pointer, drawn heavier on every line it is on.
   */
  terms?: { hovered: { node: string; occurrence: number } | null } | null;
  /**
   * The web addresses drawn in the nodes' text that open (#1038, CS6), by
   * node, and the one under the pointer, drawn heavier on every line.
   */
  links?: { open: OpenLinks; hovered: { node: string; occurrence: number } | null } | null;
  /** The nodes with an error or a warning, each with its worst (PL4). */
  problems?: ReadonlyMap<string, ProblemMarkSeverity> | null;
  /**
   * What the proposal open adds and changes (PP4): nodes by SACM id, lines
   * by relationship id. An added node is outlined whole, a changed one in
   * dashes, so they are told apart without the colour; an added line is
   * drawn in the proposal's colour.
   */
  proposed?: ProposedMarks | null;
  /**
   * The nodes of the user's active review request (DL16): a dotted outline
   * with round corners around each, and at its top left corner a mark of
   * its check (step 2 of docs/roadmap/review-progress.md): a ring to check,
   * a half-filled disc being checked, a disc with a tick checked. Status
   * the application lays over the diagram, as the problem marks are, never
   * GSN notation: the node's shape, border and decorators are as they
   * were. Drawn only while a request is open, and not with a proposal
   * open, which has marks of its own.
   */
  requested?: RequestedMarks | null;
  /**
   * What Find found (FN14): beneath the diagram and outside each shape, a
   * band about what has all that was looked for, and a thin line, clear of
   * the shape, about what has it in part, so they are told apart without
   * the colour. Of a line, along it. As wide at every zoom, so what was
   * found is seen from far out. Status, never GSN notation.
   */
  found?: FoundMarks | null;
  /**
   * The split of an export being chosen (X2): the nodes the diagram may be
   * cut at are drawn in full and the rest faint, and each node cut at is
   * outlined, with GSN's off-diagram triangle on its top edge, where the
   * fragment it heads begins. Only the export dialog's picture asks it.
   */
  cuts?: CutMarks | null;
  /**
   * The keyboard's active node or line, while the canvas has the focus and
   * the last input was a key (#1293, #1291): a node by `drawnKey`, so one
   * copy of a shared leaf, or a line by `edgeKey`. Its ring is DATUM's focus
   * ring, which the browser draws only on the canvas's host (APG, managing
   * focus with aria-activedescendant).
   */
  focus?: string | null;
  /** The overview's pictures alone (#1488): what it says of each node, never drawn on the diagram itself. */
  overview?: ReadonlyMap<string, OverviewMark>;
  /** What a change to the product affects (#1489), in the overview's pictures alone, in place of `overview`. */
  change?: ChangeMarks | null;
}

/**
 * How the overview marks a node for a change (#1489): evidence to look at
 * again, filled; what rests on it, a heavier outline in the same colour; of
 * which nothing is known, a dashed outline and a question mark; what rests on
 * that and on nothing to look at again, a dotted outline. What has no mark is
 * faint.
 */
export type ChangeMark = 'again' | 'rests' | 'unknown' | 'aboveUnknown';

const CHANGE_DASH: { [mark in ChangeMark]?: readonly [number, number] } = { unknown: [4, 3], aboveUnknown: [1.5, 3] };

/** The marks by node, and the lines from what is looked at again up to what rests on it, by `edgeKey`. */
export interface ChangeMarks {
  nodes: ReadonlyMap<string, ChangeMark>;
  lines: ReadonlySet<string>;
}

/** What the overview says of a node of its pictures (#1488). */
export interface OverviewMark {
  /** Reviewed: filled. Partly: outlined, as in the diagram. Never: a dashed outline. Null, for a node no review checks: not filled. */
  review: 'never' | 'partly' | 'reviewed' | null;
  /** A gap decided on: a filled diamond. Incomplete, with no mark in the argument: a ring. */
  unfinished: 'gap' | 'incomplete' | null;
}

/** The nodes an export's split may be cut at, and those it is (X2). */
export interface CutMarks {
  candidates: ReadonlySet<string>;
  chosen: ReadonlySet<string>;
}

/** The nodes a review request covers, those of them checked, and those being checked: some passes filed, not all (DL16, RP2). */
export interface RequestedMarks {
  nodes: ReadonlySet<string>;
  checked: ReadonlySet<string>;
  being?: ReadonlySet<string>;
}

/** Where a requested node's check stands, as its mark shows it. */
export type RequestedCheck = 'toCheck' | 'being' | 'checked';

/** What was found, by SACM id: elements, modules, relationships and the claims that describe an ACP. */
export interface FoundMarks {
  whole: ReadonlySet<string>;
  part: ReadonlySet<string>;
}

/** A found mark, from and to, in CSS px out from the shape's outline: the ground between keeps a selected one's outline its own, in forced colours too. An ACP's is about its square and its label. */
const FOUND: Record<keyof FoundMarks, readonly [number, number]> = { whole: [2, 5], part: [2, 3] };
/** Along a line it leaves the ground clear, which a defeated line's cross and the arrowhead are read on. */
const FOUND_LINE: Record<keyof FoundMarks, readonly [number, number]> = { whole: [5, 8], part: [5, 6] };

/** How far out a found mark reaches as it is drawn, in CSS px: its band takes whole device rows. */
const foundReach = ([from, to]: readonly [number, number], dpr: number) => from + strokeRows(to - from, dpr) / dpr;

/** How much further out than `gap` the middle of a 2px outline goes, to be 2px clear of the mark of a node or an ACP found; else 0. */
function foundRoom(id: string, marks: Marks, gap: number, dpr: number): number {
  const as = foundAs(id, marks);
  return as ? Math.max(0, foundReach(FOUND[as], dpr) + 3 - gap) : 0;
}

/** How the thing with this id was found, if it was. */
function foundAs(id: string, marks: Marks): keyof FoundMarks | null {
  if (!marks.found || marks.move) return null;
  return marks.found.whole.has(id) ? 'whole' : marks.found.part.has(id) ? 'part' : null;
}

export interface ProposedMarks {
  added: ReadonlySet<string>;
  changed: ReadonlySet<string>;
  /** What the proposals it is built on add and change (AU4): theirs, dotted and fainter. */
  theirs?: ReadonlySet<string>;
}

/** How far outside its shape a proposed node's outline is, in CSS px, whatever the zoom. */
const PROPOSED_GAP = 5;
/** How far outside its shape a requested node's outline is, and its corners' radius, in CSS px whatever the zoom. */
const REQUESTED_GAP = 6;
const REQUESTED_RADIUS = 8;

/** A requested node's mark's size, in CSS px: this at 50% and nearer, whatever the zoom. Smaller than a problem mark. */
export const REQUESTED_MARK = 14;
/** Its smallest, zoomed far out: as a problem mark's, so the two are seen side by side. */
export const REQUESTED_MARK_SMALLEST = 8;

/** A requested node's mark's size at `scale`: 14 px from 50%, shrinking to 8 px by about 29%. */
export function requestedMarkSize(scale: number): number {
  return clamp(REQUESTED_MARK * 2 * scale, REQUESTED_MARK_SMALLEST, REQUESTED_MARK);
}

/**
 * Where a requested node's mark is, in CSS px of the canvas: its centre on
 * the top left corner of the request's outline, a few pixels outside the
 * node's shape, so it covers nothing GSN draws; the problem mark is at the
 * shape's top right.
 */
export function requestedMarkCentre(node: DiagramNode, viewport: Viewport): Point {
  const { rect } = node.shape;
  return { x: rect.x * viewport.scale + viewport.offsetX - REQUESTED_GAP, y: rect.y * viewport.scale + viewport.offsetY - REQUESTED_GAP };
}

/** What a node's problem mark shows: its worst problem's severity (PL4). */
export type ProblemMarkSeverity = 'error' | 'warning';

/** A problem mark's size, in CSS px: this at 50% and nearer, whatever the zoom. */
export const PROBLEM_MARK = 16;
/** Its smallest, zoomed far out, where a node is a few times its size. */
export const PROBLEM_MARK_SMALLEST = 8;

/**
 * Between a problem mark and the public decorator it keeps clear of, in CSS
 * px: as far as the decorator keeps from a round outline (af-layout's
 * `PUBLIC_GAP`).
 */
export const PROBLEM_MARK_CLEAR = 2;

/** A problem mark's size at `scale`: 16 px from 50%, shrinking to 8 px by 25%, so far out it does not cover the nodes. */
export function problemMarkSize(scale: number): number {
  return clamp(PROBLEM_MARK * 2 * scale, PROBLEM_MARK_SMALLEST, PROBLEM_MARK);
}

/** A dome's problem mark's height in diagram units: below its letter, and on the shape. */
function domeMarkY(node: DiagramNode, dome: number, scale: number): number {
  const { rect } = node.shape;
  const half = problemMarkSize(scale) / 2 / scale;
  const below = node.decorators.reduce(
    (lowest, decorator) => (decorator.type === 'letter' ? Math.max(lowest, decorator.baseline + decorator.size * 0.25 + half + 2 / scale) : lowest),
    rect.y + dome,
  );
  return Math.min(below, rect.y + rect.height);
}

/**
 * Whether a problem mark `half` across from its centre `at` comes within
 * `PROBLEM_MARK_CLEAR` of `part`, all in CSS px. Its ink, an error's disc or
 * a warning's triangle, is within a box `half` to each side, from `half`
 * above it to 0.8 `half` below, and a disc `half` in radius.
 */
function markMeets(at: Point, half: number, part: Rect): boolean {
  const clear = PROBLEM_MARK_CLEAR;
  const right = part.x + part.width;
  const bottom = part.y + part.height;
  if (at.x - half - clear < right && at.x + half + clear > part.x && at.y - half - clear < bottom && at.y + half * 0.8 + clear > part.y) return true;
  return Math.hypot(clamp(at.x, part.x, right) - at.x, clamp(at.y, part.y, bottom) - at.y) < half + clear;
}

/**
 * Where a node's problem mark is, in CSS px of the canvas: its centre on the
 * top right corner of the node's shape (PL4), where no line arrives (a line
 * of support arrives at the middle of the top). A box's corner; on an
 * ellipse or a circle, the point of the curve half way round to the right.
 * A public node's decorator is at its top right too (R26), and the mark
 * never covers it (#1022): where it would, at the size the mark is drawn,
 * the mark on an ellipse or a circle goes down the curve until it is below
 * the decorator, while it stays above the middle of the side, where a line
 * of context arrives; on any other shape, or further down than that, it
 * rises until it is above the decorator. A defeated node's cross reaches
 * its corners too, and the mark gives way to it as well (#1035,
 * `crossedMarkCentre`), and to the diagram's `edges` that meet the node.
 */
export function problemMarkCentre(node: DiagramNode, viewport: Viewport, edges: readonly DiagramEdge[]): Point {
  const { rect } = node.shape;
  const { scale, offsetX, offsetY } = viewport;
  const round = node.shape.type === 'ellipse' || node.shape.type === 'circle';
  // A dome has its letter at the top right: the mark goes on its right
  // side, at the arch's foot or, on a narrow dome, low enough to clear the
  // letter at the size the mark is drawn.
  const corner =
    node.shape.type === 'dome'
      ? { x: rect.x + rect.width, y: domeMarkY(node, node.shape.dome, scale) }
      : round
        ? { x: rect.x + (rect.width / 2) * (1 + Math.SQRT1_2), y: rect.y + (rect.height / 2) * (1 - Math.SQRT1_2) }
        : { x: rect.x + rect.width, y: rect.y };
  if (node.decorators.some((decorator) => decorator.type === 'defeated')) return crossedMarkCentre(node, corner, viewport, edges);
  const centre = { x: corner.x * scale + offsetX, y: corner.y * scale + offsetY };
  if (!node.decorators.some((decorator) => decorator.type === 'public')) return centre;
  // The public decorator's tab and symbol on screen.
  const parts = node.decorators
    .flatMap((decorator) => (decorator.type === 'public' ? [decorator.tab, decorator.symbol] : []))
    .map((part) => ({ x: part.x * scale + offsetX, y: part.y * scale + offsetY, width: part.width * scale, height: part.height * scale }));
  const half = problemMarkSize(scale) / 2;
  const meets = (at: Point) => parts.some((part) => markMeets(at, half, part));
  if (!meets(centre)) return centre;
  if (round) {
    const a = (rect.width / 2) * scale;
    const b = (rect.height / 2) * scale;
    const middle = (rect.y + rect.height / 2) * scale + offsetY;
    const y = Math.max(...parts.map((part) => part.y + part.height)) + half + PROBLEM_MARK_CLEAR;
    // Below the decorator by the clearance, so clear of it by construction:
    // not measured again, which rounding could put a hair inside.
    if (y + half + PROBLEM_MARK_CLEAR <= middle) {
      return { x: (rect.x + rect.width / 2) * scale + offsetX + a * Math.sqrt(Math.max(0, 1 - ((middle - y) / b) ** 2)), y };
    }
  }
  return { x: centre.x, y: Math.min(...parts.map((part) => part.y)) - half - PROBLEM_MARK_CLEAR };
}

/** How far a mark moves at a time while it looks for a clear place, in CSS px. */
const MARK_STEP = 0.5;
/** The most steps it rises: far beyond any decorator, and an end with data that is not a number. */
const MARK_RISE_STEPS = 1000;

/**
 * Where a defeated node's problem mark is (#1035), in CSS px of the canvas.
 * GSN's cross spans the whole shape, from corner to corner (DF3, Table
 * 1:6-1), and is never shortened: the mark, which is not notation, gives
 * way. Its ink keeps `PROBLEM_MARK_CLEAR` from each stroke's ink, from a
 * public decorator as any mark does, from an away element's letter, from
 * the middle of the right side, where a line of context arrives, and from
 * each line of `edges` that arrives at the node or leaves it, as the
 * layout draws it (a node in the context of several has their lines
 * arriving beside the middle of its side, at af-layout's ports): at
 * `corner` (in diagram units) if
 * that is clear; else at the first place down the outline from there that
 * is, the curve of an ellipse or a circle, the right side of any other
 * shape, above the middle of the side, where a line of context arrives;
 * else straight up from `corner` until it is clear. Worked out with the
 * node's diagram origin at the canvas's, so a pan moves it exactly.
 */
function crossedMarkCentre(node: DiagramNode, corner: Point, viewport: Viewport, edges: readonly DiagramEdge[]): Point {
  const { rect } = node.shape;
  const { scale, offsetX, offsetY } = viewport;
  const on = (p: Point): Point => ({ x: p.x * scale, y: p.y * scale });
  const strokes = node.decorators.flatMap((decorator) => (decorator.type === 'defeated' ? decorator.cross.strokes.map(([a, b]) => [on(a), on(b)] as const) : []));
  // The lines that meet the node: each piece of their line, and the sides
  // of an arrowhead whose tip is on it.
  const lines = edges.flatMap((edge) => {
    const arrives = !edge.toRelationship && edge.to === node.id;
    if (!arrives && edge.from !== node.id) return [];
    const pieces = edge.points.slice(1).map((point, index) => [on(edge.points[index]!), on(point)] as const);
    const head = arrives ? edge.head.map((point, index) => [on(point), on(edge.head[(index + 1) % edge.head.length]!)] as const) : [];
    return [...pieces, ...head];
  });
  // What else it keeps clear of: a public decorator; an away element's
  // letter, in the box af-layout keeps for it; and the middle of the right
  // side, where a line of context arrives.
  const parts = [
    ...node.decorators.flatMap((decorator) =>
      decorator.type === 'public'
        ? [decorator.tab, decorator.symbol]
        : decorator.type === 'letter'
          ? [{ x: decorator.x, y: decorator.baseline - decorator.size, width: decorator.size, height: decorator.size * 1.25 }]
          : [],
    ),
    { x: rect.x + rect.width, y: rect.y + rect.height / 2, width: 0, height: 0 },
  ].map((part) => ({ x: part.x * scale, y: part.y * scale, width: part.width * scale, height: part.height * scale }));
  const half = problemMarkSize(scale) / 2;
  // A stroke's ink is half its width either side of its line; a line's, at
  // most half a selected line's.
  const reach = PROBLEM_MARK_CLEAR + CROSS_WIDTH / 2;
  const lineReach = PROBLEM_MARK_CLEAR + EDGE_WIDTH.selected / 2;
  const clear = (at: Point) =>
    strokes.every(([a, b]) => strokeToMark(a, b, at, half) >= reach) &&
    lines.every(([a, b]) => strokeToMark(a, b, at, half) >= lineReach) &&
    !parts.some((part) => markMeets(at, half, part));
  const placed = (at: Point): Point => ({ x: at.x + offsetX, y: at.y + offsetY });
  const start = on(corner);
  if (clear(start)) return placed(start);
  const round = node.shape.type === 'ellipse' || node.shape.type === 'circle';
  const middle = (rect.y + rect.height / 2) * scale;
  const a = (rect.width / 2) * scale;
  const b = (rect.height / 2) * scale;
  const centreX = (rect.x + rect.width / 2) * scale;
  const right = (rect.x + rect.width) * scale;
  for (let y = start.y + MARK_STEP; y + half + PROBLEM_MARK_CLEAR <= middle; y += MARK_STEP) {
    const at = { x: round ? centreX + a * Math.sqrt(Math.max(0, 1 - ((middle - y) / b) ** 2)) : right, y };
    if (clear(at)) return placed(at);
  }
  for (let step = 1; step <= MARK_RISE_STEPS; step += 1) {
    const at = { x: start.x, y: start.y - step * MARK_STEP };
    if (clear(at)) return placed(at);
  }
  return placed(start);
}

/** How far `p` is from the segment `a`–`b`. */
function toSegment(p: Point, a: Point, b: Point): number {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const t = clamp(((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy || 1), 0, 1);
  return Math.hypot(a.x + t * dx - p.x, a.y + t * dy - p.y);
}

/** How far the segment `a`–`b` is from the segment `c`–`d`, 0 where they meet. */
function segmentsApart(a: Point, b: Point, c: Point, d: Point): number {
  const side = (o: Point, p: Point, q: Point) => (p.x - o.x) * (q.y - o.y) - (p.y - o.y) * (q.x - o.x);
  if (side(a, b, c) * side(a, b, d) <= 0 && side(c, d, a) * side(c, d, b) <= 0) return 0;
  return Math.min(toSegment(a, c, d), toSegment(b, c, d), toSegment(c, a, b), toSegment(d, a, b));
}

/**
 * How far the segment `a`–`b` is from the ink of a problem mark centred at
 * `at`, `half` across, 0 where it crosses it: the nearer of an error's disc,
 * `half` in radius, and a warning's triangle, `half` above, `half` to each
 * side and 0.8 `half` below, so that one place serves either.
 */
function strokeToMark(a: Point, b: Point, at: Point, half: number): number {
  const disc = Math.max(0, toSegment(at, a, b) - half);
  const corners = [
    { x: at.x, y: at.y - half },
    { x: at.x + half, y: at.y + half * 0.8 },
    { x: at.x - half, y: at.y + half * 0.8 },
  ];
  const side = (o: Point, p: Point, q: Point) => Math.sign((p.x - o.x) * (q.y - o.y) - (p.y - o.y) * (q.x - o.x));
  const sides = corners.map((corner, index) => side(corner, corners[(index + 1) % 3]!, a));
  if (sides.every((each) => each >= 0) || sides.every((each) => each <= 0)) return 0;
  const triangle = Math.min(...corners.map((corner, index) => segmentsApart(a, b, corner, corners[(index + 1) % 3]!)));
  return Math.min(disc, triangle);
}

/** Where a problem mark is drawn: of the node `id`, or of the ACP whose description `id` is. */
export interface ProblemPlace {
  id: string;
  /** Apart for each copy of a shared leaf (#996), and for each line a description is on. */
  key: string;
  /** Its centre, in CSS px of the canvas. */
  at: Point;
}

/**
 * Where the problem marks are: on each node with one, and beside the square
 * of each ACP whose description has one (#1595), beside its line and clear
 * of its label. `squareOf` is the square as it is drawn, in CSS px.
 */
function problemPlaces(
  diagram: Diagram,
  viewport: Viewport,
  problems: ReadonlyMap<string, ProblemMarkSeverity>,
  squareOf: (square: Rect, viewport: Viewport) => Rect = drawnSquare,
): ProblemPlace[] {
  const half = problemMarkSize(viewport.scale) / 2;
  const nodes = diagram.nodes.filter((node) => problems.has(node.id)).map((node) => ({ id: node.id, key: drawnKey(node), at: problemMarkCentre(node, viewport, diagram.edges) }));
  const acps = diagram.edges.flatMap((edge) =>
    edge.acps
      .filter((acp) => acp.description && problems.has(acp.claim))
      .map((acp) => {
        const square = squareOf(acp.square, viewport);
        const [x, y, beside] = [square.x + square.width / 2, square.y + square.height / 2, square.width / 2 + half + PROBLEM_MARK_CLEAR];
        const { label } = acp;
        const words = drawnSquare({ x: label.x, y: label.baseline - label.size, width: label.width, height: label.size * 1.3 }, viewport);
        // On either side of the line, never along it: the side the label is
        // not on, else the one farther from it.
        const sides = runsAcross(edge, acp) ? [{ x, y: y + beside }, { x, y: y - beside }] : [{ x: x - beside, y }, { x: x + beside, y }];
        const apart = (at: Point) => Math.hypot(clamp(at.x, words.x, words.x + words.width) - at.x, clamp(at.y, words.y, words.y + words.height) - at.y);
        const at = apart(sides[1]!) > apart(sides[0]!) ? sides[1]! : sides[0]!;
        return { id: acp.claim, key: `${acp.claim} ${edgeKey(edge)}`, at };
      }),
  );
  return [...nodes, ...acps];
}

/** Whether the line runs across, rather than down, where the ACP's square is on it. */
function runsAcross(edge: DiagramEdge, { square }: AcpMark): boolean {
  const centre = { x: square.x + square.width / 2, y: square.y + square.height / 2 };
  let across = false;
  let nearest = Infinity;
  edge.points.slice(1).forEach((to, index) => {
    const from = edge.points[index]!;
    const away = segmentsApart(centre, centre, from, to);
    if (away >= nearest) return;
    nearest = away;
    across = Math.abs(to.x - from.x) > Math.abs(to.y - from.y);
  });
  return across;
}

/** A place of the diagram in CSS px of the canvas. */
function drawnSquare(square: Rect, { scale, offsetX, offsetY }: Viewport): Rect {
  return { x: square.x * scale + offsetX, y: square.y * scale + offsetY, width: square.width * scale, height: square.height * scale };
}

/**
 * The problem mark under the canvas point, with a margin of 2 px, or null.
 * The mark is over its node, so it is asked first. Of marks that overlap,
 * the nearest; as near, the last drawn, which is on top.
 */
export function hitProblemMark(
  diagram: Diagram,
  viewport: Viewport,
  x: number,
  y: number,
  problems: ReadonlyMap<string, ProblemMarkSeverity> | null | undefined,
): ProblemPlace | null {
  if (!problems || problems.size === 0) return null;
  const reach = problemMarkSize(viewport.scale) / 2 + 2;
  let nearest: ProblemPlace | null = null;
  let least = Infinity;
  for (const place of problemPlaces(diagram, viewport, problems)) {
    const { at } = place;
    const away = Math.hypot(x - at.x, y - at.y);
    if (Math.abs(x - at.x) > reach || Math.abs(y - at.y) > reach || away > least) continue;
    [nearest, least] = [place, away];
  }
  return nearest;
}

/** A use of a term under a canvas point: its node, and the mark under the point. */
export interface TermHit {
  node: string;
  mark: TermMark;
}

/** A web address drawn in a node's text that opens: a mark, and the address it opens. */
export interface OpenLink {
  mark: LinkMark;
  href: string;
}

/** The addresses that open, by the drawn node they are in (`drawnKey`: a shared leaf's copies apart). */
export type OpenLinks = ReadonlyMap<string, readonly OpenLink[]>;

/** The marks of `diagram` that open, as `hrefOf` reads each address: a candidate it refuses is text. */
export function openLinks(diagram: Diagram, hrefOf: (address: string) => string | null): OpenLinks {
  const open = new Map<string, OpenLink[]>();
  for (const node of diagram.nodes) {
    for (const mark of node.links) {
      const href = hrefOf(mark.address);
      if (href === null) continue;
      const key = drawnKey(node);
      const kept = open.get(key) ?? [];
      kept.push({ mark, href });
      open.set(key, kept);
    }
  }
  return open;
}

export interface LinkHit {
  /** The drawn node (`drawnKey`). */
  node: string;
  link: OpenLink;
}

export interface MoveMarks {
  source: string;
  allowed: ReadonlySet<string>;
  /** For a moved challenge: the lines (`edgeKey`) it may go to. */
  lines?: ReadonlySet<string>;
}

export interface Badge {
  pointer: Point;
  label: string;
}

/** How faint what a move cannot go to is drawn. */
const FAINT = 0.35;

/** Diagram coordinates to CSS pixels: `x * scale + offsetX`. */
export interface Viewport {
  scale: number;
  offsetX: number;
  offsetY: number;
}

export const MIN_SCALE = 0.1;
export const MAX_SCALE = 4;
const FIT_MARGIN = 16;

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** The viewport that fits `bounds` in a `width` × `height` canvas, centred, at most 100% and at least `least`. */
export function fit(bounds: Rect, width: number, height: number, least = MIN_SCALE): Viewport {
  const room = (size: number) => Math.max(size - 2 * FIT_MARGIN, 1);
  // At most 100%: fitting never enlarges a small diagram.
  const scale = Math.max(Math.min(room(width) / bounds.width, room(height) / bounds.height, 1), least);
  return {
    scale,
    offsetX: (width - bounds.width * scale) / 2 - bounds.x * scale,
    offsetY: (height - bounds.height * scale) / 2 - bounds.y * scale,
  };
}

/** A view made for a canvas of the size `from`, in one of the size `to`: the point at its centre stays there. */
export function inRoom(viewport: Viewport, from: { width: number; height: number }, to: { width: number; height: number }): Viewport {
  return { ...viewport, offsetX: viewport.offsetX + (to.width - from.width) / 2, offsetY: viewport.offsetY + (to.height - from.height) / 2 };
}

/**
 * Zooms by `factor` about the canvas point (`x`, `y`) in CSS px, which stays
 * where it is, within 10% to 400%.
 */
export function zoomAbout(viewport: Viewport, factor: number, x: number, y: number): Viewport {
  const scale = clamp(viewport.scale * factor, MIN_SCALE, MAX_SCALE);
  const k = scale / viewport.scale;
  return { scale, offsetX: x - (x - viewport.offsetX) * k, offsetY: y - (y - viewport.offsetY) * k };
}

/** The viewport moved by (`dx`, `dy`) CSS px. */
export function pan(viewport: Viewport, dx: number, dy: number): Viewport {
  return { ...viewport, offsetX: viewport.offsetX + dx, offsetY: viewport.offsetY + dy };
}

/** A canvas point in CSS px as a diagram point. */
export function toDiagram(viewport: Viewport, x: number, y: number): Point {
  return { x: (x - viewport.offsetX) / viewport.scale, y: (y - viewport.offsetY) / viewport.scale };
}

/** Whether the diagram point lies inside the node's shape, its outline included. */
export function insideShape(node: DiagramNode, point: Point): boolean {
  const shape = node.shape;
  const { x, y, width, height } = shape.rect;
  // A module or contract reference's tabs are its shape too.
  if (referenceTabs(node).some((tab) => within(tab, point))) return true;
  if (point.x < x || point.x > x + width || point.y < y || point.y > y + height) return false;
  switch (shape.type) {
    case 'ellipse':
    case 'circle': {
      const dx = (point.x - (x + width / 2)) / (width / 2);
      const dy = (point.y - (y + height / 2)) / (height / 2);
      return dx * dx + dy * dy <= 1;
    }
    case 'parallelogram': {
      // The left edge runs from (x + skew, y) down to (x, y + height); the right edge likewise.
      const shift = shape.skew * (1 - (point.y - y) / height);
      return point.x >= x + shift && point.x <= x + width - shape.skew + shift;
    }
    case 'dome': {
      // Above the dome's base, inside its half ellipse; below it, the box.
      if (point.y >= y + shape.dome) return true;
      const dx = (point.x - (x + width / 2)) / (width / 2);
      const dy = (point.y - (y + shape.dome)) / shape.dome;
      return dx * dx + dy * dy <= 1;
    }
    case 'diamond': {
      // A choice (E14): inside the four lines between its edges' midpoints.
      const dx = Math.abs(point.x - (x + width / 2)) / (width / 2);
      const dy = Math.abs(point.y - (y + height / 2)) / (height / 2);
      return dx + dy <= 1;
    }
    case 'roundedTop': {
      // In a top corner, inside its circle; anywhere else, the box.
      const r = shape.radius;
      if (point.y >= y + r) return true;
      const cx = point.x < x + r ? x + r : point.x > x + width - r ? x + width - r : point.x;
      return Math.hypot(point.x - cx, point.y - (y + r)) <= r;
    }
    default:
      return true;
  }
}

type Box = { x: number; y: number; width: number; height: number };

function within(rect: Box, point: Point): boolean {
  return point.x >= rect.x && point.x <= rect.x + rect.width && point.y >= rect.y && point.y <= rect.y + rect.height;
}

/**
 * The smaller rectangles a module reference (one, at the top left) and a
 * contract reference (two, at the top left and bottom right) have adjoining
 * their rectangle (GSN v3 Table 1:4-1), as the core placed them; none for
 * any other shape.
 */
export function referenceTabs(node: DiagramNode): Box[] {
  const shape = node.shape;
  if (shape.type === 'moduleReference') return [shape.tab];
  if (shape.type === 'contractReference') return [shape.tab, shape.bottomTab];
  return [];
}

/** The node under the canvas point (`x`, `y`) in CSS px: the one drawn last, on top. */
export function hitTest(diagram: Diagram, viewport: Viewport, x: number, y: number): DiagramNode | null {
  const point = toDiagram(viewport, x, y);
  for (let index = diagram.nodes.length - 1; index >= 0; index -= 1) {
    const node = diagram.nodes[index];
    if (insideShape(node, point)) return node;
  }
  return null;
}

/**
 * What names one edge of the diagram: its relationship and its two ends. One
 * SACM relationship may be drawn as several edges (an inference through a
 * Strategy, or with several premises), and each is selected by itself. An XML
 * id holds no space, so the key cannot be a node's id.
 */
export function edgeKey(edge: Pick<DiagramEdge, 'relationship' | 'from' | 'to'>): string {
  return `${edge.relationship} ${edge.from} ${edge.to}`;
}

/** The edge with this key, or null. */
export function findEdge(diagram: Diagram, key: string): DiagramEdge | null {
  return diagram.edges.find((edge) => edgeKey(edge) === key) ?? null;
}

/** Whether what is selected by `id`, a node, a line or an ACP by its Claim, is drawn. */
export function isDrawn(diagram: Diagram, id: string): boolean {
  return diagram.nodes.some((node) => node.id === id) || findEdge(diagram, id) !== null || diagram.edges.some((edge) => edge.relationship === id || edge.acps.some((acp) => acp.claim === id));
}

/** How near a line the pointer selects it, in CSS px on either side. */
export const EDGE_REACH = 5;

/** How far the diagram point is from the segment `a` to `b`. */
function segmentDistance(point: Point, a: Point, b: Point): number {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const length = dx * dx + dy * dy;
  const t = length === 0 ? 0 : clamp(((point.x - a.x) * dx + (point.y - a.y) * dy) / length, 0, 1);
  return Math.hypot(point.x - (a.x + dx * t), point.y - (a.y + dy * t));
}

/** How far the diagram point is from the edge's line and arrowhead. */
export function edgeDistance(edge: DiagramEdge, point: Point): number {
  const [tip, left, right] = edge.head;
  const line = [...edge.points, tip];
  let nearest = Infinity;
  for (let index = 1; index < line.length; index += 1) {
    nearest = Math.min(nearest, segmentDistance(point, line[index - 1], line[index]));
  }
  return Math.min(nearest, segmentDistance(point, tip, left), segmentDistance(point, tip, right), segmentDistance(point, left, right));
}

/** Whether the diagram point is on the label of `edge`'s solid ball, where it is drawn at `scale`. */
function onBallLabel(edge: DiagramEdge, point: Point, scale: number): boolean {
  const label = edge.multiplicity?.label;
  if (!label || label.size * scale < SMALLEST_TEXT_PX) return false;
  return point.x >= label.x && point.x <= label.x + label.width && point.y >= label.baseline - label.size && point.y <= label.baseline + label.size * 0.3;
}

/** How far the pointer's diagram point is from what is drawn of the edge: its ball's label is the line's too (#1579). */
function pointerDistance(edge: DiagramEdge, point: Point, scale: number): number {
  return onBallLabel(edge, point, scale) ? 0 : edgeDistance(edge, point);
}

/**
 * The edge whose line, or its solid ball's label, is within `EDGE_REACH` CSS
 * px of the canvas point (`x`, `y`): the nearest, and of two as near, the
 * one drawn last. The reach is on screen, so a line is as easy to take at
 * any zoom.
 */
export function hitEdge(diagram: Diagram, viewport: Viewport, x: number, y: number): DiagramEdge | null {
  const point = toDiagram(viewport, x, y);
  const reach = EDGE_REACH / viewport.scale;
  let found: DiagramEdge | null = null;
  let nearest = reach;
  for (const edge of diagram.edges) {
    const { bounds } = edge;
    const near =
      point.x >= bounds.x - reach && point.x <= bounds.x + bounds.width + reach && point.y >= bounds.y - reach && point.y <= bounds.y + bounds.height + reach;
    // The label may reach past the line's own bounds.
    if (!near && !onBallLabel(edge, point, viewport.scale)) continue;
    const distance = pointerDistance(edge, point, viewport.scale);
    if (distance <= nearest) {
      nearest = distance;
      found = edge;
    }
  }
  return found;
}

/**
 * The one line under the canvas point, for what changes the argument there:
 * where lines of several relationships are as near, as on a trunk sibling
 * lines share, it is not said which the pointer means, and none is.
 * `ambiguous` says so. Lines of one relationship, such as a Strategy's
 * premises, are one relationship to challenge, and the nearest is taken.
 */
export function hitOneEdge(diagram: Diagram, viewport: Viewport, x: number, y: number): { edge: DiagramEdge | null; ambiguous: boolean } {
  const found = hitEdge(diagram, viewport, x, y);
  if (!found) return { edge: null, ambiguous: false };
  const point = toDiagram(viewport, x, y);
  // As near within a pixel on screen.
  const nearest = pointerDistance(found, point, viewport.scale) + 1 / viewport.scale;
  const ambiguous = diagram.edges.some((edge) => edge.relationship !== found.relationship && pointerDistance(edge, point, viewport.scale) <= nearest);
  return ambiguous ? { edge: null, ambiguous } : { edge: found, ambiguous };
}

/**
 * The assurance claim point under the canvas point: on its square, with a
 * margin of 2 px on screen, or on its label. Null anywhere else.
 */
export function hitAcp(diagram: Diagram, viewport: Viewport, x: number, y: number): AcpMark | null {
  const point = toDiagram(viewport, x, y);
  // A small margin on screen, so a click on the line beside it is the line's.
  const reach = 2 / viewport.scale;
  for (const edge of diagram.edges) {
    for (const acp of edge.acps) {
      const { square, label } = acp;
      const onSquare =
        point.x >= square.x - reach &&
        point.x <= square.x + square.width + reach &&
        point.y >= square.y - reach &&
        point.y <= square.y + square.height + reach;
      const onLabel =
        point.x >= label.x && point.x <= label.x + label.width && point.y >= label.baseline - label.size && point.y <= label.baseline + label.size * 0.3;
      if (onSquare || onLabel) return acp;
    }
  }
  return null;
}

/**
 * The assurance claim points on `edge`: each a solid square on the line, in
 * the line's colour, and its label beside it as an identifier is drawn,
 * underlined as another link is where a click opens the confidence argument
 * in a diagram of its own (#2022). Far out, the squares alone.
 */
function drawAcps(context: CanvasRenderingContext2D, edge: DiagramEdge, palette: Palette, families: Families, scale: number, marks: Marks, pixels: Pixels) {
  // As drawEdge strokes the line: marked when selected, or a place.
  const key = edgeKey(edge);
  const marked = marks.selected === key || marks.move?.lines?.has(key) === true;
  for (const acp of edge.acps) {
    const { square, label } = acp;
    // Its Claim selected, as a description is: the ACP is marked.
    context.fillStyle = marked || marks.selected === acp.claim ? palette.selectedLine : palette.line;
    context.fillRect(square.x, square.y, square.width, square.height);
    if (label.size * scale < SMALLEST_TEXT_PX) continue;
    context.fillStyle = palette.secondary;
    context.font = `${label.weight} ${label.size}px ${families.identifier}`;
    // The overview draws a description's square larger: its label is as much farther off.
    const off = marks.overview?.has(acp.claim) && acp.package === null ? Math.max(0, (OVERVIEW_ACP / scale - square.width) / 2) : 0;
    const side = labelSide(acp);
    const x = label.x + (side === 'right' ? off : side === 'left' ? -off : 0);
    const baseline = label.baseline + (side === 'above' ? -off : side === 'below' ? off : 0);
    context.fillText(label.text, x, baseline);
    // Not in the overview's picture, where a click shows the node in its list.
    if (opensElsewhere(acp) && !marks.overview) underlineAt(context, x, baseline, label.width, 1, pixels);
  }
}

/** Whether a click on an ACP opens another diagram: its confidence argument is in a package of its own, not a description or a goal drawn here. */
export function opensElsewhere(acp: Pick<AcpMark, 'package'>): boolean {
  return acp.package !== null;
}

/** Where an ACP's label is of its square. */
function labelSide({ square, label }: AcpMark): 'left' | 'right' | 'above' | 'below' {
  if (label.x >= square.x + square.width) return 'right';
  if (label.x + label.width <= square.x) return 'left';
  return label.baseline > square.y + square.height ? 'below' : 'above';
}

/**
 * The other argument package whose name is under the canvas point: a node of
 * another package, in a package's diagram, shows it in its `package` lines,
 * and a click there opens that package. Null anywhere else.
 */
export function hitPackage(diagram: Diagram, viewport: Viewport, x: number, y: number): string | null {
  const node = hitTest(diagram, viewport, x, y);
  if (!node?.package) return null;
  const point = toDiagram(viewport, x, y);
  const on = node.text.some(
    (line) =>
      line.role === 'package' &&
      point.x >= line.x &&
      point.x <= line.x + line.width &&
      point.y >= line.baseline - line.size &&
      point.y <= line.baseline + line.size * 0.3,
  );
  return on ? node.package : null;
}

/**
 * The module a module or contract reference names, when its tab or, near
 * enough to read, its module identifier is under the canvas point: a click
 * there opens that module's diagram (R27) or contract module (R30). Null
 * anywhere else, and on a reference whose module is not drawn
 * (AF-VIEW-022).
 */
export function hitModuleReference(diagram: Diagram, viewport: Viewport, x: number, y: number): string | null {
  const node = hitTest(diagram, viewport, x, y);
  if (!node?.opensModule) return null;
  const point = toDiagram(viewport, x, y);
  const lines = isFar(node, viewport.scale) ? [] : node.text.filter((line) => line.role === 'identifier');
  const on =
    referenceTabs(node).some((tab) => within(tab, point)) ||
    lines.some((line) => within({ x: line.x, y: line.baseline - line.size, width: line.width, height: line.size * 1.3 }, point));
  return on ? node.opensModule : null;
}

/**
 * The away element whose module identifier or symbol is under the canvas
 * point: a click there opens the module that holds the element it repeats,
 * with that element selected (MX14). Null anywhere else.
 */
export function hitAway(diagram: Diagram, viewport: Viewport, x: number, y: number): { cites: string; package: string } | null {
  const node = hitTest(diagram, viewport, x, y);
  const away = node?.away;
  // One of a linked file opens nothing: that file is not shown (SF3).
  if (!away || away.file !== null) return null;
  const point = toDiagram(viewport, x, y);
  const within = (rect: { x: number; y: number; width: number; height: number }) =>
    point.x >= rect.x && point.x <= rect.x + rect.width && point.y >= rect.y && point.y <= rect.y + rect.height;
  // Zoomed far out the label is not drawn, so only the symbol is a link.
  const label = isFar(node!, viewport.scale) ? [] : away.label;
  const on =
    within(away.symbol) ||
    within(away.tab) ||
    label.some((line) => within({ x: line.x, y: line.baseline - line.size, width: line.width, height: line.size * 1.3 }));
  return on ? { cites: away.cites, package: away.package } : null;
}

/**
 * What is under the canvas point: the id of a node, which is drawn over the
 * lines, or else the key of the edge whose line is there.
 */
export function hitId(diagram: Diagram, viewport: Viewport, x: number, y: number): string | null {
  const node = hitTest(diagram, viewport, x, y);
  if (node) return node.id;
  const edge = hitEdge(diagram, viewport, x, y);
  return edge ? edgeKey(edge) : null;
}

/**
 * What keys a node as drawn: its SACM id, and, for a copy of a shared leaf
 * (#996), the node it is drawn under, after a space, which no XML id holds.
 */
export function drawnKey(node: Pick<DiagramNode, 'id' | 'copyUnder'>): string {
  return node.copyUnder === null ? node.id : `${node.id} ${node.copyUnder}`;
}

/** Every node drawn for `id`: each copy of a shared leaf (#996), else the one node, else none. */
export function drawnNodes(diagram: Diagram, id: string): DiagramNode[] {
  return diagram.nodes.filter((node) => node.id === id);
}

/**
 * The node drawn for `id`: of a shared leaf's copies (#996), the one under
 * `under` when that is one of them, else the first.
 */
export function drawnNode(diagram: Diagram, id: string, under: string | null = null): DiagramNode | undefined {
  let first: DiagramNode | undefined;
  for (const node of diagram.nodes) {
    if (node.id !== id) continue;
    if (node.copyUnder === under) return node;
    first ??= node;
  }
  return first;
}

/**
 * The node drawn for `id` to point at in `viewport`, a canvas `width` by
 * `height`: of a shared leaf's copies (#996), the one under `under` when it
 * is wholly in view, else the first wholly in view, else the one under
 * `under`, else the first. With no view, as `drawnNode`.
 */
export function copyToShow(
  diagram: Diagram,
  id: string,
  viewport: Viewport | null,
  width: number,
  height: number,
  under: string | null = null,
): DiagramNode | undefined {
  const copies = drawnNodes(diagram, id);
  if (copies.length <= 1 || viewport === null) return drawnNode(diagram, id, under);
  const inView = (node: DiagramNode) => reveal(viewport, node.bounds, width, height) === viewport;
  const chosen = copies.find((node) => node.copyUnder === under);
  if (chosen && inView(chosen)) return chosen;
  return copies.find(inView) ?? chosen ?? copies[0];
}

/**
 * Everything drawn for the node with this id, the edge with this key, or the
 * ACP whose Claim has this id (its square and its label); null when it is
 * none of them.
 */
export function boundsOf(diagram: Diagram, id: string): Rect | null {
  const node = drawnNode(diagram, id);
  if (node) return node.bounds;
  const edge = findEdge(diagram, id);
  if (edge) return edge.bounds;
  for (const { acps } of diagram.edges) {
    const acp = acps.find((each) => each.claim === id);
    if (acp) return acpBounds(acp);
  }
  return null;
}

/** The ACPs that are a description (R17): no node is drawn for their Claim, so what is said of it is said at the square. */
export function describedAcps(diagram: Diagram): AcpMark[] {
  return diagram.edges.flatMap((edge) => edge.acps).filter((acp) => acp.description);
}

/** What of an ACP is drawn at `scale`: its square, and its label while that is. */
const acpDrawn = (acp: AcpMark, scale: number): Rect => (acp.label.size * scale < SMALLEST_TEXT_PX ? acp.square : acpBounds(acp));

function acpBounds({ square, label }: AcpMark): Rect {
  const x = Math.min(square.x, label.x);
  const y = Math.min(square.y, label.baseline - label.size);
  return {
    x,
    y,
    width: Math.max(square.x + square.width, label.x + label.width) - x,
    height: Math.max(square.y + square.height, label.baseline + label.size * 0.3) - y,
  };
}

/** The font families: names and statements, and identifiers. */
export interface Families {
  text: string;
  identifier: string;
}

export interface Drawn {
  nodes: number;
  edges: number;
}

/** Text smaller than this on screen is not drawn: only identifiers are (DATUM's canvas rule 5). */
export const SMALLEST_TEXT_PX = 7;
/** The identifier's size on screen when zoomed far out: `type.metadata`. */
const FAR_IDENTIFIER_PX = 12;
/** The smallest it is set at, to fit a narrow node, before it is cut short. */
const FAR_IDENTIFIER_MIN_PX = 9;

/** The part of the diagram in view, in diagram coordinates. */
export function visibleArea(viewport: Viewport, width: number, height: number): Rect {
  return {
    x: -viewport.offsetX / viewport.scale,
    y: -viewport.offsetY / viewport.scale,
    width: width / viewport.scale,
    height: height / viewport.scale,
  };
}

/** Whether two rectangles share some area. */
export function overlaps(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;
}

/**
 * Paints `diagram` on a backing store of `width` × `height` CSS px at `dpr`
 * device pixels each. Returns what was drawn.
 */
export function draw(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  viewport: Viewport,
  palette: Palette,
  families: Families,
  size: { width: number; height: number; dpr: number },
  marks: Marks = { selected: null, hovered: null },
): Drawn {
  const { scale, offsetX, offsetY } = viewport;
  context.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  context.fillStyle = palette.ground;
  context.fillRect(0, 0, size.width, size.height);
  drawGrid(context, viewport, palette, size);
  context.setTransform(size.dpr * scale, 0, 0, size.dpr * scale, size.dpr * offsetX, size.dpr * offsetY);
  // Outlines and lines on whole device pixels (#1090), as the underlines are (#1082).
  const pixels: Pixels = { scale, offsetX, offsetY, dpr: size.dpr };
  const snap = snapper(pixels);
  context.lineWidth = snap.width(1);
  context.lineJoin = 'round';

  // Only what is in view is drawn.
  const visible = visibleArea(viewport, size.width, size.height);
  const drawn = { nodes: 0, edges: 0 };
  // A marked line goes over the others, the selected one last.
  // Drawn last, so over the rest: the selected line, the hovered, and the
  // lines a moved challenge may go to over the faint ones.
  const places = marks.move?.lines;
  const rank = (edge: DiagramEdge) => {
    const key = edgeKey(edge);
    return key === marks.selected ? 3 : key === marks.hovered ? 2 : places?.has(key) ? 1 : 0;
  };
  const edges = marks.selected || marks.hovered || places ? [...diagram.edges].sort((a, b) => rank(a) - rank(b)) : diagram.edges;
  const move = marks.move ?? null;
  // Before the focus ring, which the clear ground beside a found line would cut.
  if (marks.found && !move) drawFoundMarks(context, diagram, palette, snap, scale, visible, marks);
  // The active line's ring, beneath the diagram: nodes, other lines and
  // labels stay over it.
  const focusedLine = marks.focus ? diagram.edges.find((edge) => edgeKey(edge) === marks.focus) : undefined;
  if (focusedLine && overlaps(focusedLine.bounds, visible)) drawLineRing(context, focusedLine, palette, snap, marks);
  // The active node's ring, outside its shape and beneath the lines, so
  // the arrowheads that reach it stay whole; outside a proposal's or a
  // review request's outline, where it has one.
  const focusedNode = marks.focus && !focusedLine ? diagram.nodes.find((node) => drawnKey(node) === marks.focus) : undefined;
  if (focusedNode && overlaps(focusedNode.bounds, visible))
    drawNodeRing(context, focusedNode, palette, snap, scale, outlineWidth(focusedNode, palette, marks, scale, snap.dpr), ringBeyond(focusedNode.id, marks, move !== null, focusedNode, palette.forced, snap.dpr));
  // The nodes a Case Explorer row names, and the lines between them, in full (#1309).
  const chosen = !move && marks.chosen && marks.chosen.size > 0 ? marks.chosen : null;
  // What rests on a change (#1489): in forced colours by weight alone, as the mark's colour need not show on the ground.
  const affectedPalette = palette.forced ? palette : { ...palette, line: palette.warning };
  // Forced colours are the user's contrast: nothing is faint in them, the marks being told apart by weight, fill and dashes.
  const elseAlpha = palette.forced ? 1 : FAINT;
  if (move) context.globalAlpha = FAINT;
  for (const edge of edges) {
    if (!overlaps(edge.bounds, visible)) continue;
    // A line a moved challenge may go to is drawn in full.
    if (move) context.globalAlpha = move.lines?.has(edgeKey(edge)) ? 1 : FAINT;
    else if (chosen) context.globalAlpha = chosen.has(edge.from) && chosen.has(edge.to) ? 1 : FAINT;
    const carries = marks.change?.lines.has(edgeKey(edge)) === true;
    if (marks.change) context.globalAlpha = carries ? 1 : elseAlpha;
    drawEdge(context, edge, carries ? affectedPalette : palette, snap, scale, marks);
    drawAcps(context, edge, palette, families, scale, marks, pixels);
    drawBallLabel(context, edge, palette, families, scale);
    drawn.edges += 1;
  }
  const cuts = marks.cuts ?? null;
  for (const node of diagram.nodes) {
    if (!overlaps(node.bounds, visible)) continue;
    // While a move is chosen, only the node moved and where it may go are
    // drawn in full; while a split is, only the nodes it may be cut at.
    if (move) context.globalAlpha = node.id === move.source || move.allowed.has(node.id) ? 1 : FAINT;
    else if (cuts) context.globalAlpha = cuts.candidates.has(node.id) ? 1 : FAINT;
    else if (chosen) context.globalAlpha = chosen.has(node.id) ? 1 : FAINT;
    const affected = marks.change?.nodes.get(node.id);
    if (marks.change) context.globalAlpha = affected ? 1 : elseAlpha;
    const said = marks.overview?.get(node.id);
    // Reviewed: filled with the identifier's colour, the text in the paper's.
    // An away element, reviewed in its own module: not filled at all.
    const colours =
      affected === 'again'
        ? { ...palette, fill: palette.warning, hover: palette.warning, line: affectedPalette.line, secondary: palette.onWarning, text: palette.onWarning }
        : affected === 'rests'
        ? affectedPalette
        : said?.review === 'reviewed'
        ? { ...palette, fill: palette.secondary, hover: palette.line, secondary: palette.fill, text: palette.fill }
        : said?.review === null
          ? { ...palette, fill: palette.ground }
          : palette;
    drawNode(context, node, colours, families, scale, marks, pixels, snap);
    drawn.nodes += 1;
  }
  context.globalAlpha = 1;
  if (marks.requested && !marks.proposed && !move) drawRequestedMarks(context, diagram, viewport, palette, marks.requested, size, visible, snap, marks);
  if (marks.proposed && !move) drawProposedMarks(context, diagram, palette, marks.proposed, snap, scale, visible, marks);
  if (marks.problems && marks.problems.size > 0 && !move) drawProblemMarks(context, diagram, viewport, palette, marks.problems, size, marks);
  if (marks.change) drawUnknownMarks(context, diagram, viewport, palette, families, marks.change, size);
  if (marks.overview) drawOverviewMarks(context, diagram, viewport, palette, marks.overview, size);
  if (cuts && !move) drawCutMarks(context, diagram, palette, cuts, snap, scale, visible, marks);
  if (marks.badge) drawBadge(context, marks.badge, palette, families, size.dpr);
  return drawn;
}

/** A question mark at the top right of each node nothing is known about (#1489), of one size whatever the zoom. */
function drawUnknownMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  viewport: Viewport,
  palette: Palette,
  families: Families,
  { nodes }: ChangeMarks,
  size: { width: number; dpr: number },
) {
  context.save();
  context.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  context.font = `600 12px ${families.text}`;
  context.textAlign = 'left';
  context.textBaseline = 'alphabetic';
  context.fillStyle = palette.text;
  for (const node of diagram.nodes) {
    if (nodes.get(node.id) !== 'unknown') continue;
    const { rect } = node.shape;
    // Whole within the picture, whose margin is less than its width.
    context.fillText('?', Math.min((rect.x + rect.width) * viewport.scale + viewport.offsetX + 2, size.width - 8), rect.y * viewport.scale + viewport.offsetY + 8);
  }
  context.restore();
}

/** Half the size of the overview's mark for what is not finished, in CSS px whatever the zoom. */
const UNFINISHED_HALF = 5;

/** The least an ACP's square is drawn in the overview's pictures, in CSS px: its outline tells its review apart. */
const OVERVIEW_ACP = 9;

/** An ACP's square in the overview's pictures, in CSS px of the canvas. */
function overviewSquare(square: Rect, viewport: Viewport): Rect {
  const side = Math.max(OVERVIEW_ACP, square.width * viewport.scale);
  return {
    x: (square.x + square.width / 2) * viewport.scale + viewport.offsetX - side / 2,
    y: (square.y + square.height / 2) * viewport.scale + viewport.offsetY - side / 2,
    width: side,
    height: side,
  };
}

/** What is not finished, on the lower edge of each node (#1488), and how far each ACP's description is reviewed, as a node's fill and outline say it: told apart by shape, not by colour alone. */
function drawOverviewMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  viewport: Viewport,
  palette: Palette,
  overview: ReadonlyMap<string, OverviewMark>,
  size: { dpr: number },
) {
  context.save();
  context.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  for (const acp of describedAcps(diagram)) {
    const review = overview.get(acp.claim)?.review;
    if (!review) continue;
    const { x, y, width, height } = overviewSquare(acp.square, viewport);
    context.fillStyle = review === 'reviewed' ? palette.line : palette.ground;
    context.fillRect(x, y, width, height);
    context.strokeStyle = palette.line;
    context.lineWidth = 1;
    context.setLineDash(review === 'never' ? [2, 2] : []);
    context.strokeRect(x + 0.5, y + 0.5, width - 1, height - 1);
  }
  context.setLineDash([]);
  for (const node of diagram.nodes) {
    const unfinished = overview.get(node.id)?.unfinished;
    if (!unfinished) continue;
    const { rect } = node.shape;
    // GSN's own undeveloped diamond is covered by the mark, not doubled.
    const undeveloped = node.decorators.find((decorator) => decorator.type === 'undeveloped');
    const x = (undeveloped?.centre.x ?? rect.x + rect.width / 2) * viewport.scale + viewport.offsetX;
    const half = Math.max(UNFINISHED_HALF, (undeveloped?.half ?? 0) * viewport.scale + 1);
    // Else below the node, off its identifier and GSN's to-be-supported-by-contract symbol.
    const contract = node.decorators.find((decorator) => decorator.type === 'contract');
    const below = contract ? contract.symbol.y + contract.symbol.height : rect.y + rect.height;
    const y = (undeveloped?.centre.y ?? below) * viewport.scale + viewport.offsetY + (undeveloped ? 0 : half);
    context.beginPath();
    if (unfinished === 'gap') {
      context.moveTo(x, y - half);
      context.lineTo(x + half, y);
      context.lineTo(x, y + half);
      context.lineTo(x - half, y);
      context.closePath();
      context.fillStyle = palette.warning;
      context.fill();
      context.strokeStyle = palette.forced ? palette.line : palette.ground;
      context.lineWidth = 1;
    } else {
      context.arc(x, y, half - 1, 0, Math.PI * 2);
      context.fillStyle = palette.ground;
      context.fill();
      context.strokeStyle = palette.warning;
      context.lineWidth = 2;
    }
    context.stroke();
  }
  context.restore();
}

/** What Find found (FN14), beneath the diagram: its lines, then the squares on them, then its nodes. */
function drawFoundMarks(context: CanvasRenderingContext2D, diagram: Diagram, palette: Palette, snap: Snap, scale: number, visible: Rect, marks: Marks) {
  const colour = palette.found ?? palette.line;
  const reach = FOUND_LINE.whole[1] / scale;
  const near = { x: visible.x - reach, y: visible.y - reach, width: visible.width + reach * 2, height: visible.height + reach * 2 };
  for (const edge of diagram.edges) {
    if (!overlaps(edge.bounds, near)) continue;
    const as = foundAs(edge.relationship, marks);
    if (as) lineBand(context, edge, snap, marks, FOUND_LINE[as], colour, 'to');
  }
  // Then the ground beside them all, so lines with one stem leave each other's mark whole.
  for (const edge of diagram.edges) {
    const as = overlaps(edge.bounds, near) ? foundAs(edge.relationship, marks) : null;
    if (as) lineBand(context, edge, snap, marks, FOUND_LINE[as], palette.ground, 'from');
  }
  context.save();
  context.strokeStyle = colour;
  for (const acp of describedAcps(diagram)) {
    const as = foundAs(acp.claim, marks);
    if (!as || !overlaps(acpBounds(acp), near)) continue;
    const [from, to] = FOUND[as];
    const { x, y, width, height } = snap.around(acpDrawn(acp, scale), 0, (from + to) / 2, to - from);
    context.lineWidth = snap.width(to - from);
    context.strokeRect(x, y, width, height);
  }
  context.restore();
  for (const node of diagram.nodes) {
    const as = foundAs(node.id, marks);
    if (!as || !overlaps(node.bounds, near)) continue;
    // Outside a selected choice's ring (#1353).
    nodeBand(context, node, snap, scale, outlineWidth(node, palette, marks, scale, snap.dpr), FOUND[as], ringRoom(node, marks, palette.forced, snap.dpr).along, colour);
  }
}

/**
 * What the proposal open adds and changes (PP4): an outline a few pixels
 * outside each node's shape, whole for an added node and dashed for a
 * changed one, in the proposal's colour.
 */
function drawProposedMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  palette: Palette,
  proposed: ProposedMarks,
  snap: Snap,
  scale: number,
  visible: Rect,
  marks: Marks,
) {
  context.save();
  context.strokeStyle = palette.proposed;
  context.lineWidth = snap.width(2);
  // Placed from the node's snapped outline, as far from it on every side
  // (#1090), and outside a selected choice's ring (#1353).
  // What was found has its band between.
  const beyond = (id: string) => foundRoom(id, marks, PROPOSED_GAP, snap.dpr);
  const around = (node: DiagramNode) => snap.around(node.shape.rect, outlineWidth(node, palette, marks, scale, snap.dpr), PROPOSED_GAP + beyond(node.id) + ringRoom(node, marks, palette.forced, snap.dpr).box, 2);
  for (const node of diagram.nodes) {
    const added = proposed.added.has(node.id);
    if (!added && !proposed.changed.has(node.id)) continue;
    if (!overlaps(node.bounds, visible)) continue;
    const { x, y, width, height } = around(node);
    context.setLineDash(added ? [] : [6 / scale, 4 / scale]);
    context.strokeRect(x, y, width, height);
  }
  // An ACP's description: its square is marked, with the label while it is
  // drawn, which starts nearer to the square than the outline is.
  const squares = describedAcps(diagram).filter((acp) => overlaps(acpBounds(acp), visible));
  const aroundAcp = (acp: AcpMark) => snap.around(acpDrawn(acp, scale), 0, PROPOSED_GAP + beyond(acp.claim), 2);
  for (const acp of squares) {
    const added = proposed.added.has(acp.claim);
    if (!added && !proposed.changed.has(acp.claim)) continue;
    const { x, y, width, height } = aroundAcp(acp);
    context.setLineDash(added ? [] : [6 / scale, 4 / scale]);
    context.strokeRect(x, y, width, height);
  }
  // Those it is built on: their changes as theirs, dotted and fainter.
  if (proposed.theirs && proposed.theirs.size > 0) {
    context.globalAlpha = 0.6;
    context.setLineDash([2 / scale, 3 / scale]);
    for (const node of diagram.nodes) {
      if (!proposed.theirs.has(node.id) || proposed.added.has(node.id) || proposed.changed.has(node.id)) continue;
      if (!overlaps(node.bounds, visible)) continue;
      const { x, y, width, height } = around(node);
      context.strokeRect(x, y, width, height);
    }
    for (const acp of squares) {
      if (!proposed.theirs.has(acp.claim) || proposed.added.has(acp.claim) || proposed.changed.has(acp.claim)) continue;
      const { x, y, width, height } = aroundAcp(acp);
      context.strokeRect(x, y, width, height);
    }
  }
  context.restore();
}

/**
 * The nodes of the user's review request (DL16): an outline with round
 * corners a few pixels outside each node's shape, dotted, and at its top
 * left corner a mark of the node's check, in the request's colour and told
 * apart by shape, so it is seen without the colour (step 2 of
 * docs/roadmap/review-progress.md): a ring to check, a ring half filled
 * being checked, a disc with a tick checked. The problem mark is at the top
 * right. The outline and the marks are the application's status over the
 * diagram, never GSN notation: nothing of the node's own is changed.
 */
function drawRequestedMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  viewport: Viewport,
  palette: Palette,
  requested: RequestedMarks,
  size: { width: number; height: number; dpr: number },
  visible: Rect,
  snap: Snap,
  marks: Marks,
) {
  const { scale } = viewport;
  context.save();
  context.strokeStyle = palette.requested;
  context.lineCap = 'round';
  const radius = REQUESTED_RADIUS / scale;
  context.lineWidth = snap.width(2);
  context.setLineDash([0.5 / scale, 4.5 / scale]);
  // A node just out of view may have its outline and mark in it.
  const reach = (REQUESTED_GAP + REQUESTED_MARK / 2 + 2) / scale;
  const near = { x: visible.x - reach, y: visible.y - reach, width: visible.width + reach * 2, height: visible.height + reach * 2 };
  const shown: DiagramNode[] = [];
  for (const node of diagram.nodes) {
    if (!requested.nodes.has(node.id) || !overlaps(node.bounds, near)) continue;
    // Placed from the node's snapped outline, as far from it on every side
    // (#1090), and outside a selected choice's ring (#1353), its mark on that corner.
    const out = REQUESTED_GAP + foundRoom(node.id, marks, REQUESTED_GAP, snap.dpr) + ringRoom(node, marks, palette.forced, snap.dpr).box;
    const { x, y, width, height } = snap.around(node.shape.rect, outlineWidth(node, palette, marks, scale, snap.dpr), out, 2);
    context.beginPath();
    context.roundRect(x, y, width, height, radius);
    context.stroke();
    shown.push(node);
  }
  // The marks over every outline, in CSS px whatever the zoom.
  context.setLineDash([]);
  context.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  const half = requestedMarkSize(scale) / 2;
  for (const node of shown) {
    const centre = requestedMarkCentre(node, viewport);
    const further = foundRoom(node.id, marks, REQUESTED_GAP, snap.dpr) + ringRoom(node, marks, palette.forced, snap.dpr).box;
    const [x, y] = [centre.x - further, centre.y - further];
    if (x < -half || y < -half || x > size.width + half || y > size.height + half) continue;
    const check: RequestedCheck = requested.checked.has(node.id) ? 'checked' : requested.being?.has(node.id) ? 'being' : 'toCheck';
    // The focus ring goes round the request's outline, so under its mark.
    if (marks.focus === drawnKey(node)) {
      context.beginPath();
      context.arc(x, y, half, 0, Math.PI * 2);
      drawBadgeHalo(context, palette);
    }
    drawRequestedMark(context, palette, check, x, y, half);
  }
  context.restore();
}

/**
 * One requested node's mark, centred at `x`, `y` in CSS px, `half` across:
 * a ring on the node's fill to check; the same ring with its left half
 * filled being checked; a filled disc with a tick in the node's fill
 * checked.
 */
function drawRequestedMark(context: CanvasRenderingContext2D, palette: Palette, check: RequestedCheck, x: number, y: number, half: number) {
  const ring = half > 5 ? 1.5 : 1.25;
  const inner = half - ring / 2;
  context.lineCap = 'round';
  context.lineJoin = 'round';
  if (check === 'checked') {
    context.fillStyle = palette.requested;
    context.beginPath();
    context.arc(x, y, half, 0, Math.PI * 2);
    context.fill();
    context.strokeStyle = palette.fill;
    context.lineWidth = half > 5 ? 1.75 : 1.25;
    context.beginPath();
    context.moveTo(x - half * 0.45, y + half * 0.05);
    context.lineTo(x - half * 0.1, y + half * 0.4);
    context.lineTo(x + half * 0.5, y - half * 0.35);
    context.stroke();
    return;
  }
  // A ring on the node's fill, so the outline's dots do not show through.
  context.fillStyle = palette.fill;
  context.beginPath();
  context.arc(x, y, half, 0, Math.PI * 2);
  context.fill();
  if (check === 'being') {
    // Its left half filled: begun, not done.
    context.fillStyle = palette.requested;
    context.beginPath();
    context.moveTo(x, y);
    context.arc(x, y, inner, Math.PI / 2, (Math.PI * 3) / 2);
    context.closePath();
    context.fill();
  }
  context.strokeStyle = palette.requested;
  context.lineWidth = ring;
  context.beginPath();
  context.arc(x, y, inner, 0, Math.PI * 2);
  context.stroke();
}

/**
 * The nodes an export is cut at (X2): an outline a few pixels outside the
 * shape, as a review request's, in the selection's colour, and a shaded
 * triangle a third of the top edge wide at its left, pointing up: where the
 * off-diagram decorator goes in the fragment the node heads (§1:2.2.20).
 */
function drawCutMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  palette: Palette,
  cuts: CutMarks,
  snap: Snap,
  scale: number,
  visible: Rect,
  marks: Marks,
) {
  context.save();
  context.strokeStyle = palette.selectedLine;
  context.fillStyle = palette.selectedLine;
  context.lineWidth = snap.width(2);
  for (const node of diagram.nodes) {
    if (!cuts.chosen.has(node.id) || !overlaps(node.bounds, visible)) continue;
    // Placed from the node's snapped outline, as far from it on every side (#1090).
    const ring = snap.around(node.shape.rect, outlineWidth(node, palette, marks, scale, snap.dpr), REQUESTED_GAP, 2);
    context.beginPath();
    context.roundRect(ring.x, ring.y, ring.width, ring.height, REQUESTED_RADIUS / scale);
    context.stroke();
    const [a, b, y] = cutEdge(node.shape);
    const height = Math.min((b - a) / 3, 14);
    context.beginPath();
    context.moveTo(a, y);
    context.lineTo(b, y);
    context.lineTo((a + b) / 2, y - height);
    context.closePath();
    context.fill();
  }
  context.restore();
}

/**
 * Where the export puts the off-diagram triangle on a cut node's top, as
 * `af-layout` places it: a third of the straight stretch of the top edge, at
 * its left; on a curved top, the centred chord a third of the width wide.
 * Gives its left and right ends and their height.
 */
export function cutEdge(shape: Diagram['nodes'][number]['shape']): [number, number, number] {
  const { x, y, width, height } = shape.rect;
  switch (shape.type) {
    case 'parallelogram':
      return [x + shape.skew, x + shape.skew + (width - shape.skew) / 3, y];
    case 'roundedRectangle':
    case 'roundedTop':
      return [x + shape.radius, x + shape.radius + (width - 2 * shape.radius) / 3, y];
    case 'dome':
      return [x + width / 3, x + (2 * width) / 3, y];
    case 'ellipse':
    case 'circle': {
      const rise = (height / 2) * Math.sqrt(1 - 1 / 9);
      return [x + width / 3, x + (2 * width) / 3, y + height / 2 - rise];
    }
    default:
      return [x, x + width / 3, y];
  }
}

/** The ground kept round a badge that sits over a node's selection or focus lines, in CSS px. */
export const BADGE_HALO = 1;

/**
 * The ground round a badge on a selected or focused node's corner, the path
 * begun being the badge's edge: the lines stop short of it and read on past
 * it (DATUM decisions/0023, "Changed by #290", point 4; #1425). Drawn before
 * the badge is filled, `outline` px being the badge's own outline's width.
 */
function drawBadgeHalo(context: CanvasRenderingContext2D, palette: Palette, outline = 0) {
  context.lineJoin = 'round';
  context.strokeStyle = palette.ground;
  context.lineWidth = 2 * BADGE_HALO + outline;
  context.stroke();
}

/**
 * The problem marks (PL4), over the nodes in CSS px whatever the zoom: an
 * error a circle with a cross, a warning a triangle with a bar and a dot, as
 * the Problems panel marks them, each in its status colour. Not drawn while
 * a move is chosen, which has marks of its own.
 */
function drawProblemMarks(
  context: CanvasRenderingContext2D,
  diagram: Diagram,
  viewport: Viewport,
  palette: Palette,
  problems: ReadonlyMap<string, ProblemMarkSeverity>,
  size: { width: number; height: number; dpr: number },
  marks: Marks,
) {
  context.save();
  context.setTransform(size.dpr, 0, 0, size.dpr, 0, 0);
  const half = problemMarkSize(viewport.scale) / 2;
  for (const { id, key, at } of problemPlaces(diagram, viewport, problems, marks.overview ? overviewSquare : drawnSquare)) {
    const severity = problems.get(id)!;
    const haloed = marks.selected === id || marks.focus === key;
    const { x, y } = at;
    if (x < -half || y < -half || x > size.width + half || y > size.height + half) continue;
    context.lineCap = 'round';
    // Forced colours: an outline of the shape, since the fills are the system's.
    const outline = () => {
      if (!palette.forced) return;
      context.strokeStyle = palette.line;
      context.lineWidth = 1;
      context.stroke();
    };
    const halo = () => {
      if (haloed) drawBadgeHalo(context, palette, palette.forced ? 1 : 0);
    };
    const glyph = half > 6 ? 1.75 : 1.25;
    if (severity === 'error') {
      context.fillStyle = palette.error;
      context.beginPath();
      context.arc(x, y, half, 0, Math.PI * 2);
      halo();
      context.fill();
      outline();
      context.lineWidth = glyph;
      context.strokeStyle = palette.onError;
      const arm = half * 0.4;
      context.beginPath();
      context.moveTo(x - arm, y - arm);
      context.lineTo(x + arm, y + arm);
      context.moveTo(x + arm, y - arm);
      context.lineTo(x - arm, y + arm);
      context.stroke();
    } else {
      context.fillStyle = palette.warning;
      context.beginPath();
      context.moveTo(x, y - half);
      context.lineTo(x + half, y + half * 0.8);
      context.lineTo(x - half, y + half * 0.8);
      context.closePath();
      halo();
      context.fill();
      outline();
      context.lineWidth = glyph;
      context.strokeStyle = palette.onWarning;
      context.beginPath();
      context.moveTo(x, y - half * 0.3);
      context.lineTo(x, y + half * 0.2);
      context.stroke();
      context.fillStyle = palette.onWarning;
      context.beginPath();
      context.arc(x, y + half * 0.5, 1.1, 0, Math.PI * 2);
      context.fill();
    }
  }
  context.restore();
}

/** Beside the pointer, not under it: the place below stays readable. */
const BADGE_OFFSET = 14;
const BADGE_HEIGHT = 24;
const BADGE_PAD = 8;

/**
 * The mark that follows the pointer while a node is dragged: its identifier
 * and how many elements come with it, in CSS px whatever the zoom.
 */
function drawBadge(context: CanvasRenderingContext2D, badge: Badge, palette: Palette, families: Families, dpr: number) {
  context.save();
  context.setTransform(dpr, 0, 0, dpr, 0, 0);
  context.font = `600 12px ${families.text}`;
  const width = context.measureText(badge.label).width + 2 * BADGE_PAD;
  const [x, y] = [badge.pointer.x + BADGE_OFFSET, badge.pointer.y + BADGE_OFFSET];
  context.fillStyle = palette.selectedFill;
  context.strokeStyle = palette.selectedLine;
  context.lineWidth = palette.forced ? 2 : 1;
  context.beginPath();
  context.rect(x, y, width, BADGE_HEIGHT);
  context.fill();
  context.stroke();
  context.fillStyle = palette.text;
  context.textBaseline = 'middle';
  context.fillText(badge.label, x + BADGE_PAD, y + BADGE_HEIGHT / 2);
  context.restore();
}

/** The grid's pitch, in diagram units. */
export const GRID = 24;
/** Dots closer than this, in CSS px, are not drawn: they would be a tint, not a grid. */
const SMALLEST_GRID_PX = 12;

/** One tile of the grid, made once for each size and colour, for each context. */
const tiles = new WeakMap<CanvasRenderingContext2D, { key: string; pattern: CanvasPattern | null }>();

/**
 * A pattern of one dot of `dot` device px in a cell of `cell`, or null where
 * there is no document to make it in (a test's context).
 */
function gridTile(context: CanvasRenderingContext2D, cell: number, dot: number, colour: string): CanvasPattern | null {
  const key = `${cell} ${dot} ${colour}`;
  const held = tiles.get(context);
  if (held?.key === key) return held.pattern;
  let pattern: CanvasPattern | null = null;
  if (typeof document !== 'undefined') {
    const tile = document.createElement('canvas');
    tile.width = cell;
    tile.height = cell;
    const drawn = tile.getContext('2d');
    if (drawn) {
      drawn.fillStyle = colour;
      drawn.fillRect(0, 0, dot, dot);
      pattern = context.createPattern(tile, 'repeat');
    }
  }
  tiles.set(context, { key, pattern });
  return pattern;
}

/**
 * The ground's dots: one each `GRID` diagram units, so they move and scale
 * with the diagram and say where it is. Each is one CSS px at every zoom. It
 * is one fill with a pattern, whatever the number of dots.
 */
function drawGrid(context: CanvasRenderingContext2D, viewport: Viewport, palette: Palette, size: { width: number; height: number; dpr: number }) {
  const pitch = GRID * viewport.scale;
  if (palette.forced || pitch < SMALLEST_GRID_PX) return;
  // The tile is a whole number of device px, scaled to the exact pitch so the
  // dots stay on the diagram's grid however far it reaches.
  const exact = pitch * size.dpr;
  const cell = Math.round(exact);
  const pattern = gridTile(context, cell, Math.max(1, Math.round(size.dpr)), palette.grid);
  if (!pattern) return;
  const first = (offset: number) => ((offset % pitch) + pitch) % pitch;
  pattern.setTransform(
    new DOMMatrix().translateSelf(first(viewport.offsetX) * size.dpr, first(viewport.offsetY) * size.dpr).scaleSelf(exact / cell),
  );
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.fillStyle = pattern;
  context.fillRect(0, 0, size.width * size.dpr, size.height * size.dpr);
}

function polyline(context: CanvasRenderingContext2D, points: Point[]) {
  context.beginPath();
  points.forEach((point, index) => (index === 0 ? context.moveTo(point.x, point.y) : context.lineTo(point.x, point.y)));
}

/** The dashes of each line style, in CSS px: a challenge is dashed, a neutral edge dotted. */
const DASHES = { solid: [], dashed: [6, 4], dotted: [1.5, 3.5] } as const;
/**
 * A node's outline in CSS px: plain, and heavy, which a place a move may go
 * to, a hovered choice not selected, a node resting on a change and a
 * selected node too small for the line inside it take (`outlineWidth`).
 */
export const NODE_OUTLINE = { plain: 1, heavy: 2 } as const;
/**
 * A selected node's outline doubled (DATUM decisions/0023 point 3,
 * datum-ui#256; #1391): a second line, `line` CSS px, `gap` px inside the
 * outline, each rounded to whole device rows as a 1px line is, so the two
 * lines and the ground between are as wide. Selection differs by pattern,
 * not by colour alone (WCAG 1.4.1, #1296), every line stays 1px and the
 * node's footprint does not change.
 */
export const DOUBLED = { line: 1, gap: 1 } as const;
/** The least a shape is on screen, each way, to be drawn doubled: smaller, its outline is heavy instead. */
const DOUBLED_LEAST = 8;
/**
 * A line's width in CSS px: plain, under the pointer, and selected. Heavier
 * than DATUM's 1px (decisions/0023 point 4), a departure recorded with DATUM
 * (datum-ui#290, #1391): a line has no inside to double, and at 1px a
 * selected or hovered line would differ from the rest by colour alone (WCAG
 * 1.4.1).
 */
const EDGE_WIDTH = { plain: 1, hovered: 2, selected: 2.5, dropOn: 4 } as const;
/**
 * GSN's defeated cross, in CSS px: a little heavier than a plain line, so it
 * reads as a mark over the shape or line and not as one of its edges. The
 * SVG export draws it the same (`.af-cross` in af-layout's style).
 */
const CROSS_WIDTH = 1.5;

/** GSN's defeated decorator (Tables 1:6-1 and 1:6-2): its two strokes. */
function drawCross(context: CanvasRenderingContext2D, cross: Cross, colour: string, width: number) {
  context.strokeStyle = colour;
  context.lineWidth = width;
  context.lineCap = 'round';
  for (const [from, to] of cross.strokes) {
    polyline(context, [from, to]);
    context.stroke();
  }
  context.lineCap = 'butt';
}

/**
 * The width a line is drawn at, in CSS px: hover and selection change its
 * weight, and a place a moved challenge may go to is drawn as selected, the
 * one under the pointer heavier still. Its focus ring is placed from it (#1090).
 */
function edgeWidth(edge: DiagramEdge, marks: Marks): number {
  const key = edgeKey(edge);
  const hovered = marks.hovered === key;
  const place = marks.move?.lines?.has(key) === true;
  const selected = marks.selected === key || place;
  return place && hovered ? EDGE_WIDTH.dropOn : selected ? EDGE_WIDTH.selected : hovered || marks.change?.lines.has(key) ? EDGE_WIDTH.hovered : EDGE_WIDTH.plain;
}

function drawEdge(context: CanvasRenderingContext2D, edge: DiagramEdge, palette: Palette, snap: Snap, scale: number, marks: Marks) {
  // Selected and hovered are told apart by weight as well as colour
  // (`edgeWidth`). Every line a moved challenge may go to is marked as a
  // place, and the one under the pointer, where it would be dropped, the more.
  const place = marks.move?.lines?.has(edgeKey(edge)) === true;
  const selected = marks.selected === edgeKey(edge) || place;
  // A line the proposal open adds (PP4). One of a relationship it changes
  // is not marked: a relationship whose one source is removed would mark
  // every other line of it, which did not change.
  const proposed = marks.proposed?.added.has(edge.relationship) === true;
  const stroke = selected ? palette.selectedLine : proposed ? palette.proposed : palette.line;
  context.strokeStyle = stroke;
  const width = edgeWidth(edge, marks);
  // Its straight runs on the device's pixels, its curves as they are; its
  // arrowheads and ball moved with it, so they stay on it (#1090).
  const at = straightRuns([...edge.points, ...(edge.head.length > 0 ? [edge.head[0]] : [])], snap, width);
  context.lineWidth = snap.width(width);
  context.lineCap = edge.line === 'dotted' ? 'round' : 'butt';
  context.setLineDash(DASHES[edge.line].map((length) => length / scale));
  polyline(context, edge.points.map(at));
  context.stroke();
  context.setLineDash([]);
  context.lineCap = 'butt';
  // The architecture view's further heads (Table 1:4-4): a composite's
  // second chevron, and the heads of a relationship running back.
  for (const { arrowhead, points } of [{ arrowhead: edge.arrowhead, points: edge.head }, ...edge.heads]) {
    // Whole, moved as its tip is.
    const moved = at(points[0]);
    const [tip, left, right] = points.map((point, index) =>
      index === 0 ? moved : { x: point.x + moved.x - points[0].x, y: point.y + moved.y - points[0].y },
    );
    // The line into a choice's diamond has none (Figure 1:3-1; E14).
    if (arrowhead === 'none') continue;
    if (arrowhead === 'open') {
      polyline(context, [left, tip, right]);
      context.stroke();
    } else {
      polyline(context, [tip, left, right]);
      context.closePath();
      context.fillStyle = arrowhead === 'filled' ? stroke : palette.ground;
      context.fill();
      context.stroke();
    }
  }
  // GSN's ball, just before the arrowhead (E13): solid for multiplicity,
  // hollow for optionality, in the line's colour and weight.
  const ball = edge.multiplicity;
  if (ball) {
    context.beginPath();
    const centre = at(ball.centre);
    context.arc(centre.x, centre.y, ball.radius, 0, 2 * Math.PI);
    context.fillStyle = ball.kind === 'many' ? stroke : palette.ground;
    context.fill();
    context.stroke();
  }
  // GSN's defeated cross on the relationship's first edge (DF4), in the
  // line's colour, as heavy as the line when that is heavier.
  if (edge.cross) drawCross(context, edge.cross, stroke, Math.max(CROSS_WIDTH / scale, snap.width(width)));
  context.lineWidth = snap.width(1);
}

/**
 * Where a line's points are drawn: a point on a vertical run of `route`
 * (two neighbours with the same x) has its x on the device's columns, one
 * on a horizontal run its y on the rows, and every other point, a curve's,
 * stays where it is, so a curve is not bent into steps. A point off the
 * route (an arrowhead's tip, a ball) is moved as the runs it is on are.
 */
function straightRuns(route: readonly Point[], snap: Snap, css: number): (point: Point) => Point {
  const near = (a: number, b: number) => Math.abs(a - b) < 1e-6;
  const xs: number[] = [];
  const ys: number[] = [];
  for (let index = 1; index < route.length; index += 1) {
    const [a, b] = [route[index - 1], route[index]];
    if (near(a.x, b.x) && !near(a.y, b.y)) xs.push(a.x);
    if (near(a.y, b.y) && !near(a.x, b.x)) ys.push(a.y);
  }
  return (point) => ({
    x: xs.some((x) => near(x, point.x)) ? snap.x(point.x, css) : point.x,
    y: ys.some((y) => near(y, point.y)) ? snap.y(point.y, css) : point.y,
  });
}

/**
 * A solid ball's label beside it (E13), as an ACP's label is drawn. Far
 * out, the ball alone.
 */
function drawBallLabel(context: CanvasRenderingContext2D, edge: DiagramEdge, palette: Palette, families: Families, scale: number) {
  const label = edge.multiplicity?.label;
  if (!label || label.size * scale < SMALLEST_TEXT_PX) return;
  context.fillStyle = palette.secondary;
  context.font = `${label.weight} ${label.size}px ${families.identifier}`;
  context.fillText(label.text, label.x, label.baseline);
}

/**
 * A selected choice's ring, in CSS px: the second line of its doubled
 * outline, as wide as `DOUBLED`'s and as far from the diamond's edge, but
 * outside it, as the diamond is solid (DATUM decisions/0023, "Changed by
 * #290", point 2; #1425). `label` is the ground it keeps from the choice's
 * label beside it.
 */
export const CHOICE_RING = { gap: DOUBLED.gap, width: DOUBLED.line, label: 2 } as const;

/**
 * Whether `node` is a choice drawn ringed: selected, or in forced colours
 * the node a move is chosen for, which stays doubled in them (`doubled`).
 */
function ringed(node: DiagramNode, marks: Marks, forced: boolean): boolean {
  return node.shape.type === 'diamond' && (marks.move ? forced && marks.move.source === node.id : marks.selected === node.id);
}

/**
 * Where a ringed choice's ring starts and ends, in CSS px out from the
 * diamond's path: past the diamond's outline, heavier where the choice rests
 * on a change, and the gap, each by the device rows it takes, so the ground
 * between is as wide as the lines at every ratio, as inside other nodes.
 */
function ringSpan(node: DiagramNode, marks: Marks, dpr: number): { from: number; to: number } {
  const outline = !marks.move && marks.change?.nodes.get(node.id) === 'rests' ? NODE_OUTLINE.heavy : NODE_OUTLINE.plain;
  const from = (strokeRows(outline, dpr) / 2 + strokeRows(CHOICE_RING.gap, dpr)) / dpr;
  return { from, to: from + strokeRows(CHOICE_RING.width, dpr) / dpr };
}

/**
 * How much further out the marks about a node's shape go for a selected
 * choice's ring, in CSS px, so they stay as clear of it as of a shape:
 * along the shape (`along`, as the focus ring follows it) and from its
 * rectangle (`box`, as a proposal's or a review request's outline is
 * drawn, which the ring's points reach past); else 0.
 */
export function ringRoom(node: DiagramNode, marks: Marks, forced: boolean, dpr: number): { along: number; box: number } {
  if (!ringed(node, marks, forced)) return { along: 0, box: 0 };
  const { width, height } = node.shape.rect;
  const side = Math.hypot(width, height);
  const reach = ringSpan(node, marks, dpr).to;
  // The ring's point furthest past the rectangle, at its sharper corners.
  const past = (reach * side) / Math.min(width, height);
  return { along: reach, box: past + CHOICE_RING.gap };
}

/**
 * The path of a selected choice's ring: a diamond about the same centre
 * whose sides run parallel to the choice's, `out` CSS px from its path at
 * every zoom.
 */
function choiceRing(context: CanvasRenderingContext2D, rect: Rect, scale: number, out: number) {
  const a = rect.width / 2;
  const b = rect.height / 2;
  const cx = rect.x + a;
  const cy = rect.y + b;
  const away = out / scale;
  const side = Math.hypot(a, b);
  const ra = a + (away * side) / b;
  const rb = b + (away * side) / a;
  context.beginPath();
  context.moveTo(cx, cy - rb);
  context.lineTo(cx + ra, cy);
  context.lineTo(cx, cy + rb);
  context.lineTo(cx - ra, cy);
  context.closePath();
}

/**
 * A node's shape as a path, its sides on the device's pixels for an outline
 * of `css` px (#1090): the fill is the same path, so it meets the outline.
 */
function shapePath(context: CanvasRenderingContext2D, node: DiagramNode, snap: Snap, css: number) {
  const shape = node.shape;
  const { x, y, width, height } = snap.rect(shape.rect, css);
  context.beginPath();
  switch (shape.type) {
    case 'rectangle':
    case 'neutral':
      context.rect(x, y, width, height);
      break;
    case 'moduleReference':
    case 'contractReference':
      // The rectangle and its tabs, filled and outlined as one shape.
      context.rect(x, y, width, height);
      for (const tab of referenceTabs(node)) {
        const part = snap.rect(tab, css);
        context.rect(part.x, part.y, part.width, part.height);
      }
      break;
    case 'parallelogram':
      context.moveTo(x + shape.skew, y);
      context.lineTo(x + width, y);
      context.lineTo(x + width - shape.skew, y + height);
      context.lineTo(x, y + height);
      context.closePath();
      break;
    case 'roundedRectangle':
      context.roundRect(x, y, width, height, shape.radius);
      break;
    case 'ellipse':
    case 'circle':
      context.ellipse(x + width / 2, y + height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
      break;
    case 'roundedTop':
      // Its top corners rounded, its bottom square: an away context.
      context.roundRect(x, y, width, height, [shape.radius, shape.radius, 0, 0]);
      break;
    case 'diamond':
      // A choice (GSN v3 Table 1:3-1; E14): a diamond, filled solid below.
      context.moveTo(x + width / 2, y);
      context.lineTo(x + width, y + height / 2);
      context.lineTo(x + width / 2, y + height);
      context.lineTo(x, y + height / 2);
      context.closePath();
      break;
    case 'dome':
      // A semi-ellipse on a rectangle: an away assumption or justification;
      // a semi-circle, an away solution.
      context.ellipse(x + width / 2, y + shape.dome, width / 2, shape.dome, 0, Math.PI, Math.PI * 2);
      context.lineTo(x + width, y + height);
      context.lineTo(x, y + height);
      context.closePath();
      break;
  }
}

/**
 * The focus ring's rings, in CSS px out from a shape's edge: one of 2px 3px
 * clear of it, as DATUM's focus ring is, in forced colours too, where it is
 * `CanvasText` and the selection the doubled 1px `Highlight` outline, so the
 * two differ by pattern as well as by colour (DATUM decisions/0023 point 5,
 * datum-ui#290). Each is [from, to].
 */
export function focusRings(): Array<[number, number]> {
  return [[3, 5]];
}

/**
 * How much further out than its shape the active node's ring starts, in CSS
 * px: from the outer edge of a proposal's outline (2px about `PROPOSED_GAP`)
 * or a review request's (2px about `REQUESTED_GAP`), where the node has the
 * one drawn, so the ring is clear of it as of the shape; else 0.
 */
export function ringBeyond(id: string, marks: Marks, moving: boolean, node?: DiagramNode, forced = false, dpr = 1): number {
  // A selected choice's ring (#1353): the focus ring outside it, as outside the shape.
  const room = node ? ringRoom(node, marks, forced, dpr) : { along: 0, box: 0 };
  // No proposal's or request's outline is drawn while a move is chosen.
  if (moving) return room.along;
  const proposed = marks.proposed;
  const as = foundAs(id, marks);
  const plain = room.along + (as ? foundReach(FOUND[as], dpr) : 0);
  if (proposed) return proposed.added.has(id) || proposed.changed.has(id) || proposed.theirs?.has(id) ? PROPOSED_GAP + foundRoom(id, marks, PROPOSED_GAP, dpr) + room.box + 1 : plain;
  return marks.requested?.nodes.has(id) ? REQUESTED_GAP + foundRoom(id, marks, REQUESTED_GAP, dpr) + room.box + 1 : plain;
}

/** The focus ring's colour: DATUM's `focus.ring`; `CanvasText` in forced colours, as DATUM's workbench draws it, so it differs from the selection's `Highlight`. */
const ringColour = (palette: Palette) => (palette.forced ? 'CanvasText' : (palette.focus ?? 'CanvasText'));

/**
 * The keyboard's active node's ring (#1293): its shape grown by each ring's
 * middle, stroked at the ring's width, so it follows the shape at every
 * zoom. A module or contract reference's rectangles are each ringed, each
 * where the others are not.
 */
function drawNodeRing(context: CanvasRenderingContext2D, node: DiagramNode, palette: Palette, snap: Snap, scale: number, outline: number, beyond = 0) {
  for (const ring of focusRings()) nodeBand(context, node, snap, scale, outline, ring, beyond, ringColour(palette));
}

/** A band about a node, `from` and `to` CSS px out from its shape, and `beyond` further. */
function nodeBand(context: CanvasRenderingContext2D, node: DiagramNode, snap: Snap, scale: number, outline: number, [from, to]: readonly [number, number], beyond: number, colour: string) {
  context.save();
  context.strokeStyle = colour;
  context.setLineDash([]);
  const out = (beyond + (from + to) / 2) / scale;
  const ring = to - from;
  context.lineWidth = snap.width(ring);
  // Placed from the snapped outline, as far from it on every side (#1090).
  const grown = (part: Box) => snap.around(part, outline, beyond + (from + to) / 2, ring);
  const parts = [node.shape.rect, ...referenceTabs(node)];
  if (parts.length > 1) {
    parts.forEach((part, index) => {
      context.save();
      for (const other of parts) {
        if (other === parts[index]) continue;
        // Outside the other's band, as it is drawn: the two meet with no notch between.
        context.beginPath();
        context.rect(part.x - 1e4, part.y - 1e4, 2e4, 2e4);
        const { x, y, width, height } = grown(other);
        const half = snap.width(ring) / 2;
        context.rect(x + half, y + half, width - half * 2, height - half * 2);
        context.clip('evenodd');
      }
      const around = grown(part);
      context.beginPath();
      context.rect(around.x, around.y, around.width, around.height);
      context.stroke();
      context.restore();
    });
  } else {
    outsetPath(context, node, out, grown(node.shape.rect));
    context.stroke();
  }
  context.restore();
}

/**
 * The keyboard's active line's ring (#1291): a band along its whole route
 * and into its arrowhead, clear of the line by each ring's gap. Drawn
 * beneath the diagram, so it is made of strokes from the outside in, each
 * ring in the ring's colour and each gap in the ground's.
 */
function drawLineRing(context: CanvasRenderingContext2D, edge: DiagramEdge, palette: Palette, snap: Snap, marks: Marks) {
  const as = foundAs(edge.relationship, marks);
  const beyond = as ? foundReach(FOUND_LINE[as], snap.dpr) : 0;
  for (const [from, to] of focusRings().reverse()) {
    const ring = [from + beyond, to + beyond] as const;
    lineBand(context, edge, snap, marks, ring, ringColour(palette), 'to');
    lineBand(context, edge, snap, marks, ring, palette.ground, 'from');
  }
  // The ground of the ring is over the line's own mark.
  if (as) {
    lineBand(context, edge, snap, marks, FOUND_LINE[as], palette.found ?? palette.line, 'to');
    lineBand(context, edge, snap, marks, FOUND_LINE[as], palette.ground, 'from');
  }
}

/**
 * One of the two strokes of a band along both sides of a line, `from` and
 * `to` CSS px out from it: as wide as it reaches (`to`), in its colour, or
 * the clear ground within it (`from`), over that.
 */
function lineBand(context: CanvasRenderingContext2D, edge: DiagramEdge, snap: Snap, marks: Marks, [from, to]: readonly [number, number], colour: string, side: 'from' | 'to') {
  // On the route the line is drawn on, for the width it is drawn at (#1090),
  // each band an even number of rows wider than the line, so its sides are
  // on whole pixels and as far from the line on both sides. The ring stays
  // about where it is about a selected line, whatever the line's weight.
  const line = edgeWidth(edge, marks);
  const whole = [...edge.points, ...(edge.head.length > 0 ? [edge.head[0]] : [])];
  const route = whole.map(straightRuns(whole, snap, line));
  const lineRows = snap.rowsOf(line);
  const clear = (from: number) => Math.max(0, Math.round((EDGE_WIDTH.selected / 2 + from) * snap.dpr - lineRows / 2));
  const band = (from: number, to: number) => {
    const inner = clear(from);
    return [snap.rows(lineRows + 2 * inner), snap.rows(lineRows + 2 * (inner + snap.rowsOf(to - from)))];
  };
  context.save();
  context.setLineDash([]);
  context.lineJoin = 'round';
  context.lineCap = 'round';
  const [inner, outer] = band(from, to);
  context.strokeStyle = colour;
  context.lineWidth = side === 'to' ? outer : inner;
  polyline(context, route);
  context.stroke();
  context.restore();
}

/**
 * A node's shape grown by `out` on every side, as a path: the focus ring's.
 * `grown`, its rectangle grown and snapped to the device's pixels, places
 * the straight sides of the shapes that have them.
 */
function outsetPath(context: CanvasRenderingContext2D, node: DiagramNode, out: number, grown: Box) {
  const shape = node.shape;
  const polygon = (points: Point[]) => {
    const moved = outsetPolygon(points, out);
    context.beginPath();
    moved.forEach((point, index) => (index === 0 ? context.moveTo(point.x, point.y) : context.lineTo(point.x, point.y)));
    context.closePath();
  };
  if (shape.type === 'parallelogram' || shape.type === 'diamond') {
    // Slanted sides: nothing to snap.
    const { x, y, width, height } = shape.rect;
    polygon(
      shape.type === 'parallelogram'
        ? [
            { x: x + shape.skew, y },
            { x: x + width, y },
            { x: x + width - shape.skew, y: y + height },
            { x, y: y + height },
          ]
        : [
            { x: x + width / 2, y },
            { x: x + width, y: y + height / 2 },
            { x: x + width / 2, y: y + height },
            { x, y: y + height / 2 },
          ],
    );
    return;
  }
  // The shape's rectangle as `grown` places it, so the sides grown are on the device's pixels.
  const x = grown.x + out;
  const y = grown.y + out;
  const width = grown.width - out * 2;
  const height = grown.height - out * 2;
  switch (shape.type) {
    case 'roundedRectangle':
      context.beginPath();
      context.roundRect(x - out, y - out, width + out * 2, height + out * 2, shape.radius + out);
      return;
    case 'roundedTop':
      context.beginPath();
      context.roundRect(x - out, y - out, width + out * 2, height + out * 2, [shape.radius + out, shape.radius + out, 0, 0]);
      return;
    case 'ellipse':
    case 'circle':
      context.beginPath();
      context.ellipse(x + width / 2, y + height / 2, width / 2 + out, height / 2 + out, 0, 0, Math.PI * 2);
      return;
    case 'dome':
      context.beginPath();
      context.ellipse(x + width / 2, y + shape.dome, width / 2 + out, shape.dome + out, 0, Math.PI, Math.PI * 2);
      context.lineTo(x + width + out, y + height + out);
      context.lineTo(x - out, y + height + out);
      context.closePath();
      return;
    default:
      context.beginPath();
      context.rect(x - out, y - out, width + out * 2, height + out * 2);
  }
}

/**
 * An away element's compartment (GSN v3 Table 1:4-1): the line across the
 * shape, the shaded module symbol and, near enough to read, the module
 * identifier, drawn as a link, since a click on it opens the module. One
 * read through to a linked file opens nothing, so is not underlined.
 */
function drawAway(context: CanvasRenderingContext2D, node: DiagramNode, palette: Palette, families: Families, pixels: Pixels, snap: Snap, far: boolean) {
  const away = node.away;
  if (!away) return;
  const { x, width } = node.shape.rect;
  const divider = snap.y(away.divider, 1);
  polyline(context, [
    { x: snap.x(x, 1), y: divider },
    { x: snap.x(x + width, 1), y: divider },
  ]);
  context.stroke();
  // Table 1:4-1's shaded folder: tab and body alike in the theme's module
  // shade, outlined in the secondary colour. The gallery SVG, which has no
  // theme, draws the figure's own greys.
  const stroke = context.strokeStyle;
  context.strokeStyle = palette.secondary;
  for (const part of [away.tab, away.symbol]) {
    const rect = snap.rect(part, 1);
    context.beginPath();
    context.rect(rect.x, rect.y, rect.width, rect.height);
    context.fillStyle = palette.module;
    context.fill();
    context.stroke();
  }
  context.strokeStyle = stroke;
  if (far) return;
  for (const line of away.label) {
    context.fillStyle = palette.secondary;
    context.font = `${line.weight} ${line.size}px ${families.identifier}`;
    context.fillText(line.text, line.x, line.baseline);
    if (away.file === null) underlineAt(context, line.x, line.baseline, line.width, 1, pixels);
  }
}

/**
 * A node's outline's width in CSS px. A selected node keeps the plain one,
 * doubled inside (`doubled`), so its footprint does not change. A choice's
 * diamond is solid, in its outline's colour: selected, the selection's, and
 * the heavier outline says hovered. A line inside would not show on it, so
 * selected it keeps the plain one, hovered too as any selected node does,
 * and its second line is outside it (`CHOICE_RING`, #1425). A node to be doubled that is too small on screen at
 * `scale` to hold a line inside (`roomForDoubled`) takes the heavy outline
 * instead, so its selection is still not told by colour alone (WCAG 1.4.1).
 * The marks about a node are placed from it (#1090).
 */
function outlineWidth(node: DiagramNode, palette: Palette, marks: Marks, scale: number, dpr: number): number {
  const target = marks.move?.allowed.has(node.id) ?? false;
  const selected = marks.move ? marks.move.source === node.id : marks.selected === node.id;
  const hovered = marks.hovered === node.id && (!marks.move || target);
  const solid = node.shape.type === 'diamond';
  const heavier = doubled(node, palette, marks) && !roomForDoubled(node, scale, dpr);
  return target ? (hovered ? 3 : 2) : heavier || (solid && hovered && !selected) || marks.change?.nodes.get(node.id) === 'rests' ? NODE_OUTLINE.heavy : NODE_OUTLINE.plain;
}

/**
 * Whether a node has room on screen at `scale` and `dpr` for the line inside
 * its outline: more than `DOUBLED_LEAST` px each way, its text drawn as laid
 * out (not far, where its identifier is drawn across its middle), and the
 * line clear of that text and of what else is inside the node
 * (`insideClearance`, `clearOfText`), by the device rows it takes.
 */
function roomForDoubled(node: DiagramNode, scale: number, dpr: number): boolean {
  const { width, height } = node.shape.rect;
  if (width * scale <= DOUBLED_LEAST || height * scale <= DOUBLED_LEAST || isFar(node, scale)) return false;
  // From the outline's middle to the line's inner side, in CSS px.
  const inner = (strokeRows(NODE_OUTLINE.plain, dpr) / 2 + strokeRows(DOUBLED.gap, dpr) + strokeRows(DOUBLED.line, dpr)) / dpr;
  const shape = node.shape.type;
  const clearance = insideClearance({
    rounded: shape === 'roundedRectangle' || shape === 'roundedTop',
    away: node.away !== null,
    public: (shape === 'rectangle' || shape === 'neutral' || shape === 'roundedRectangle' || shape === 'roundedTop') && node.decorators.some((decorator) => decorator.type === 'public'),
    connector: node.decorators.some((decorator) => decorator.type === 'connector'),
  });
  return clearOfText(inner, scale, clearance);
}

/**
 * Whether a node is drawn with its outline doubled (#1391): selected, and
 * not a choice's solid diamond. While a move is chosen the node moved keeps
 * the plain outline, so the places it may go are the marked ones; in forced
 * colours, where those places differ only by weight from it, it stays
 * doubled, as it was drawn heavier before.
 */
function doubled(node: DiagramNode, palette: Palette, marks: Marks): boolean {
  const selected = marks.move ? marks.move.source === node.id : marks.selected === node.id;
  return selected && node.shape.type !== 'diamond' && (palette.forced || !marks.move);
}

/**
 * The path of a selected node's second line (#1391): its shape drawn
 * `DOUBLED.gap` px inside the outline, placed from the snapped outline by
 * whole device rows (`Snap.inside`), so its straight sides are on whole
 * pixels and as far in on each. A reference's line is inside its rectangle
 * alone, as its tabs are small. False, and no path, for a choice's diamond
 * and for a shape too small on screen to hold it, which takes the heavy
 * outline instead (`outlineWidth`).
 */
function doubledPath(context: CanvasRenderingContext2D, node: DiagramNode, snap: Snap, scale: number, outline: number): boolean {
  const shape = node.shape;
  if (shape.type === 'diamond') return false;
  if (!roomForDoubled(node, scale, snap.dpr)) return false;
  const outer = snap.rect(shape.rect, outline);
  const { x, y, width, height } = snap.inside(shape.rect, outline, DOUBLED.gap, DOUBLED.line);
  // From the outline's middle to the line's, in diagram units.
  const inset = x - outer.x;
  context.beginPath();
  switch (shape.type) {
    case 'rectangle':
    case 'neutral':
    case 'moduleReference':
    case 'contractReference':
      context.rect(x, y, width, height);
      break;
    case 'parallelogram': {
      const points = outsetPolygon(
        [
          { x: outer.x + shape.skew, y: outer.y },
          { x: outer.x + outer.width, y: outer.y },
          { x: outer.x + outer.width - shape.skew, y: outer.y + outer.height },
          { x: outer.x, y: outer.y + outer.height },
        ],
        -inset,
      );
      points.forEach((point, index) => (index === 0 ? context.moveTo(point.x, point.y) : context.lineTo(point.x, point.y)));
      context.closePath();
      break;
    }
    case 'roundedRectangle':
      context.roundRect(x, y, width, height, Math.max(0, shape.radius - inset));
      break;
    case 'roundedTop': {
      const radius = Math.max(0, shape.radius - inset);
      context.roundRect(x, y, width, height, [radius, radius, 0, 0]);
      break;
    }
    case 'ellipse':
    case 'circle':
      context.ellipse(x + width / 2, y + height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
      break;
    case 'dome':
      // The semi-ellipse about the outline's centre, each radius as far in.
      context.ellipse(x + width / 2, outer.y + shape.dome, width / 2, Math.max(0, shape.dome - inset), 0, Math.PI, Math.PI * 2);
      context.lineTo(x + width, y + height);
      context.lineTo(x, y + height);
      context.closePath();
      break;
  }
  return true;
}

function drawNode(
  context: CanvasRenderingContext2D,
  node: DiagramNode,
  palette: Palette,
  families: Families,
  scale: number,
  marks: Marks,
  pixels: Pixels,
  snap: Snap,
) {
  // Selected and hovered are told apart by fill and outline, never by the
  // outline's colour alone (DATUM's list treatment). The selected outline is
  // doubled as well, in normal colours as in forced ones, so the selection
  // is seen without its colour (WCAG 1.4.1, #1296; DATUM decisions/0023
  // point 3, #1391): a second 1px line 1px inside the same 1px outline, so
  // nothing moves and no GSN mark is added.
  // While a move is chosen the node moved is the marked one, and a place it
  // may go has the heavier outline: by weight, not by colour alone. The
  // node moved keeps the plain outline then, so the places stay the heavier
  // (the rest of the diagram is faint).
  const target = marks.move?.allowed.has(node.id) ?? false;
  const selected = marks.move ? marks.move.source === node.id : marks.selected === node.id;
  const hovered = marks.hovered === node.id && (!marks.move || target);
  const solid = node.shape.type === 'diamond';
  const outline = outlineWidth(node, palette, marks, scale, snap.dpr);
  // Its sides on the device's pixels for the outline's width (#1090).
  shapePath(context, node, snap, outline);
  context.fillStyle = solid ? (selected ? palette.selectedLine : palette.line) : selected ? palette.selectedFill : hovered ? palette.hover : palette.fill;
  context.fill();
  context.strokeStyle = selected || target ? palette.selectedLine : palette.line;
  context.lineWidth = snap.width(outline);
  const changed = marks.change?.nodes.get(node.id);
  const dash = (changed && CHANGE_DASH[changed]) ?? (node.shape.type === 'neutral' || marks.overview?.get(node.id)?.review === 'never' ? [4, 3] : []);
  context.setLineDash(dash.map((length) => length / scale));
  context.stroke();
  // Selected, the second line inside it, in the same colour, width and dashes (#1391).
  if (doubled(node, palette, marks) && doubledPath(context, node, snap, scale, outline)) {
    context.lineWidth = snap.width(DOUBLED.line);
    context.stroke();
  }
  context.setLineDash([]);
  // A selected choice's second line goes outside its solid diamond, where
  // one inside would not show: the cue that is not colour (WCAG 1.4.1,
  // #1353, #1425). Not GSN notation: drawn only while selected, never
  // exported or saved.
  if (ringed(node, marks, palette.forced)) {
    context.save();
    // Its label beside it is kept clear: zoomed out, the ring's side point
    // would reach the label's first letter. The ring is open there, cut
    // the gap short of the label.
    const label = node.decorators.find((decorator) => decorator.type === 'choiceLabel')?.label;
    if (label && !isFar(node, scale) && label.size * scale >= SMALLEST_TEXT_PX) {
      const { rect } = node.shape;
      const room = rect.width + rect.height;
      context.beginPath();
      context.rect(rect.x - room, rect.y - room, label.x - CHOICE_RING.label / scale - (rect.x - room), rect.height + 2 * room);
      context.clip();
    }
    // About the diamond as it is drawn, on the device's pixels.
    const { from, to } = ringSpan(node, marks, snap.dpr);
    choiceRing(context, snap.rect(node.shape.rect, outline), scale, (from + to) / 2);
    context.strokeStyle = palette.selectedLine;
    context.lineWidth = snap.width(CHOICE_RING.width);
    context.stroke();
    context.restore();
  }
  context.lineWidth = snap.width(1);

  // Zoomed far out the text is not drawn, the A and J included: only the
  // identifier, at metadata size (DATUM's canvas rule 5).
  const far = isFar(node, scale);

  for (const decorator of node.decorators) {
    if (decorator.type === 'undeveloped') {
      const { half } = decorator;
      const centre = snap.point(decorator.centre, 1);
      polyline(context, [
        { x: centre.x, y: centre.y - half },
        { x: centre.x + half, y: centre.y },
        { x: centre.x, y: centre.y + half },
        { x: centre.x - half, y: centre.y },
      ]);
      context.closePath();
      context.fillStyle = palette.ground;
      context.fill();
      context.stroke();
    } else if (decorator.type === 'uninstantiated') {
      // The diamond's upper half: drawn after a diamond about the same
      // centre, the two are GSN's combined mark (Table 1:3-2).
      const { half } = decorator;
      const centre = snap.point(decorator.centre, 1);
      polyline(context, [
        { x: centre.x, y: centre.y - half },
        { x: centre.x + half, y: centre.y },
        { x: centre.x - half, y: centre.y },
      ]);
      context.closePath();
      context.fillStyle = palette.ground;
      context.fill();
      context.stroke();
    } else if (decorator.type === 'public') {
      // GSN's public decorator (Table 1:4-1): a miniature module symbol,
      // tab and body, outlined like the shape and unshaded, so it is not
      // read as an away element's shaded symbol.
      for (const part of [decorator.tab, decorator.symbol]) {
        const rect = snap.rect(part, 1);
        context.beginPath();
        context.rect(rect.x, rect.y, rect.width, rect.height);
        context.fillStyle = palette.ground;
        context.fill();
        context.stroke();
      }
    } else if (decorator.type === 'contract') {
      // GSN's to-be-supported-by-contract decorator (Table 1:4-1): a
      // miniature contract module symbol, tab above at the left and below
      // at the right, under the goal; outlined and unshaded as the public
      // decorator is.
      for (const part of [decorator.tabs[0], decorator.tabs[1], decorator.symbol]) {
        const rect = snap.rect(part, 1);
        context.beginPath();
        context.rect(rect.x, rect.y, rect.width, rect.height);
        context.fillStyle = palette.ground;
        context.fill();
        context.stroke();
      }
    } else if (decorator.type === 'connector') {
      // An interface connector (Table 1:4-3): a small square on the
      // symbol's edge, where a line goes through the interface, labelled
      // with the interface's identifier (CA11).
      const { label } = decorator;
      const square = snap.rect(decorator.square, 1);
      context.beginPath();
      context.rect(square.x, square.y, square.width, square.height);
      context.fillStyle = palette.ground;
      context.fill();
      context.stroke();
      if (!far) {
        context.fillStyle = palette.secondary;
        context.font = `${label.weight} ${label.size}px ${families.identifier}`;
        context.fillText(label.text, label.x, label.baseline);
      }
    } else if (decorator.type === 'defeated') {
      // Drawn after the text, over it (below).
      continue;
    } else if (decorator.type === 'choiceLabel') {
      // A choice's label, "1 of 3", beside its diamond (Table 1:3-1; E14),
      // as a ball's label is drawn: far out, the diamond alone.
      const { label } = decorator;
      if (!far && label.size * scale >= SMALLEST_TEXT_PX) {
        context.fillStyle = palette.secondary;
        context.font = `${label.weight} ${label.size}px ${families.identifier}`;
        context.fillText(label.text, label.x, label.baseline);
      }
    } else if (!far) {
      // The letter is outside its shape, on the ground: in its line's colour where the shape is filled (#1488).
      context.fillStyle = marks.overview?.get(node.id)?.review === 'reviewed' || marks.change?.nodes.get(node.id) === 'again' ? palette.line : palette.text;
      context.font = `600 ${decorator.size}px ${families.text}`;
      context.fillText(decorator.text, decorator.x, decorator.baseline);
    }
  }

  // Faint beside a change (#1489) is the shape alone: its text is still to be read (WCAG 1.4.3).
  const faint = marks.change && !palette.forced && !marks.change.nodes.has(node.id);
  if (faint) context.globalAlpha = 1;
  drawAway(context, node, palette, families, pixels, snap, far);
  // GSN's defeated cross (Table 1:6-1; DF3, DF7), over the shape and its
  // text, in the outline's colour; far out too, as the shape is drawn.
  const crossed = () => {
    if (faint) context.globalAlpha = FAINT;
    for (const decorator of node.decorators) {
      if (decorator.type === 'defeated') {
        drawCross(
          context,
          decorator.cross,
          selected || target ? palette.selectedLine : marks.overview?.get(node.id)?.review === 'reviewed' || marks.change?.nodes.get(node.id) === 'again' ? palette.text : palette.line,
          CROSS_WIDTH / scale,
        );
      }
    }
    context.lineWidth = snap.width(1);
  };
  if (far) {
    drawFarIdentifier(context, node, palette, families, scale);
    crossed();
    return;
  }
  drawTerms(context, node, palette, marks, pixels);
  drawLinks(context, node, palette, marks, pixels);
  for (const line of node.text) {
    const metadata = line.role === 'identifier' || line.role === 'package';
    context.fillStyle = metadata ? palette.secondary : palette.text;
    context.font = `${line.weight} ${line.size}px ${metadata ? families.identifier : families.text}`;
    context.fillText(line.text, line.x, line.baseline);
    // The other package's name opens it, as a module reference's module
    // identifier opens its module: drawn as a link is.
    if (line.role === 'package' || (line.role === 'identifier' && node.opensModule)) {
      underlineAt(context, line.x, line.baseline, line.width, 1, pixels);
    }
  }
  crossed();
}

/** What places a line on the device's pixels: the view's scale and offsets (CSS px), and the device pixel ratio. */
export interface Pixels {
  scale: number;
  offsetX: number;
  offsetY: number;
  dpr: number;
}

/**
 * The device rows (or columns) a line of `width` CSS px takes, as DATUM's
 * Diagram canvas asks (#142): a 1px line is one CSS px rounded to whole
 * device rows, at least one, and a line of n px n times those rows, never
 * rounded on its own; at 1.5, 2 rows and 4. A width that is not whole (a
 * selected line's 2.5) is rounded to whole rows only after that.
 */
export function strokeRows(width: number, dpr: number): number {
  return Math.max(1, Math.round(width * Math.max(1, Math.round(dpr))));
}

/**
 * Places lines on whole device pixels (#1090): a drawing concern only, the
 * geometry af-layout gives is not changed, and nothing moves by more than
 * half a device pixel. Each takes the line's width in CSS px, since a line
 * of an odd number of rows is centred on a device pixel's middle and one of
 * an even number on the edge between two.
 */
export interface Snap {
  /** A line's width in diagram units: `strokeRows` device rows. */
  width(css: number): number;
  /** The device rows a line of `css` px takes (`strokeRows`). */
  rowsOf(css: number): number;
  /** `count` device rows in diagram units. */
  rows(count: number): number;
  /** The device pixel ratio. */
  dpr: number;
  /** A vertical line's x, in diagram units, on the device's columns. */
  x(x: number, css: number): number;
  /** A horizontal line's y, in diagram units, on the device's rows. */
  y(y: number, css: number): number;
  point(point: Point, css: number): Point;
  /** A rectangle whose four sides are each snapped as a line of `css` px. */
  rect(rect: Rect, css: number): Rect;
  /**
   * The path of a ring `ring` px wide about a rectangle outlined `outline`
   * px wide, its middle about `out` CSS px out from the outline's middle:
   * placed from the snapped outline's sides by a whole number of device
   * rows, the same on all four, so the ring is as far from the outline on
   * every side and its own sides are on whole pixels.
   */
  around(rect: Rect, outline: number, out: number, ring: number): Rect;
  /**
   * The path of a line `line` px wide inside a rectangle outlined `outline`
   * px wide, `gap` px of ground between them: placed from the snapped
   * outline's sides by whole device rows, the gap `strokeRows(gap)` rows,
   * the same on all four, so the line's sides are on whole pixels (#1391).
   */
  inside(rect: Rect, outline: number, gap: number, line: number): Rect;
}

/** The `Snap` of a view on a device. */
export function snapper(pixels: Pixels): Snap {
  const { scale, offsetX, offsetY, dpr } = pixels;
  const along = (value: number, offset: number, css: number) => {
    const device = (value * scale + offset) * dpr;
    const placed = strokeRows(css, dpr) % 2 === 1 ? Math.floor(device) + 0.5 : Math.round(device);
    return (placed / dpr - offset) / scale;
  };
  const x = (value: number, css: number) => along(value, offsetX, css);
  const y = (value: number, css: number) => along(value, offsetY, css);
  /** `rect` outlined `outline` px wide, snapped, each side moved out `step` device px (in, when negative). */
  const grown = (rect: Rect, outline: number, step: number): Rect => {
    const device = (value: number, offset: number) => (value * scale + offset) * dpr;
    const back = (value: number, offset: number) => (value / dpr - offset) / scale;
    const left = back(device(x(rect.x, outline), offsetX) - step, offsetX);
    const top = back(device(y(rect.y, outline), offsetY) - step, offsetY);
    const right = back(device(x(rect.x + rect.width, outline), offsetX) + step, offsetX);
    const bottom = back(device(y(rect.y + rect.height, outline), offsetY) + step, offsetY);
    return { x: left, y: top, width: right - left, height: bottom - top };
  };
  return {
    width: (css) => strokeRows(css, dpr) / dpr / scale,
    rowsOf: (css) => strokeRows(css, dpr),
    rows: (count) => count / dpr / scale,
    dpr,
    x,
    y,
    point: (point, css) => ({ x: x(point.x, css), y: y(point.y, css) }),
    rect: (rect, css) => {
      const left = x(rect.x, css);
      const top = y(rect.y, css);
      return { x: left, y: top, width: x(rect.x + rect.width, css) - left, height: y(rect.y + rect.height, css) - top };
    },
    around: (rect, outline, out, ring) => {
      const inner = strokeRows(outline, dpr);
      const band = strokeRows(ring, dpr);
      // The clear rows between the outline's outer side and the ring's inner side.
      // Never nearer than asked: what the ring is kept clear of (a selected
      // choice's ring, #1353) keeps its ground.
      const gap = Math.max(0, Math.ceil(out * dpr - inner / 2 - band / 2 - 1e-9));
      // From the outline's middle to the ring's, in device px.
      return grown(rect, outline, inner / 2 + gap + band / 2);
    },
    inside: (rect, outline, gap, line) => grown(rect, outline, -(strokeRows(outline, dpr) / 2 + strokeRows(gap, dpr) + strokeRows(line, dpr) / 2)),
  };
}

/** How far below the baseline an underline's top is, in CSS px at 100%. */
const UNDERLINE_GAP = 2;

/**
 * An underline's top and thickness in diagram units, snapped to whole
 * device pixels (#1082; DATUM's Diagram canvas asks for straight lines on
 * whole device pixels): its top `gap` below `baseline`, in CSS px at 100%
 * and scaling with the text as the contract asks, rounded to a device row;
 * and `thickness` times the rows a 1px line takes (one CSS px rounded to
 * whole rows, at least one), so the 2px line under the pointer stays twice
 * the 1px line at rest at a fractional ratio (1.5: 2 rows and 4, not 3).
 * Unsnapped, a 1px line at a fractional row spreads over two and reads
 * grey.
 */
export function underline(baseline: number, gap: number, thickness: number, pixels: Pixels): { y: number; height: number } {
  const { scale, offsetY, dpr } = pixels;
  const top = Math.round(((baseline + gap) * scale + offsetY) * dpr);
  const rows = strokeRows(thickness, dpr);
  return { y: (top / dpr - offsetY) / scale, height: rows / dpr / scale };
}

/** Fills an underline under a stretch of text, `thickness` CSS px, snapped (`underline`). */
function underlineAt(context: CanvasRenderingContext2D, x: number, baseline: number, width: number, thickness: number, pixels: Pixels) {
  const { y, height } = underline(baseline, UNDERLINE_GAP, thickness, pixels);
  context.fillRect(x, y, width, height);
}

/**
 * The underlines of the terms the node's statement uses (L5): 1 CSS px at
 * baseline + 2px in the secondary text colour, quieter than the other
 * package's name, which is a link; each inset 1 unit at both ends so two
 * terms side by side read as two. The use under the pointer is 2px in the
 * text's colour, on every line it is on.
 */
function drawTerms(context: CanvasRenderingContext2D, node: DiagramNode, palette: Palette, marks: Marks, pixels: Pixels) {
  if (!marks.terms || node.terms.length === 0) return;
  const hovered = marks.terms.hovered?.node === node.id ? marks.terms.hovered.occurrence : null;
  for (const mark of node.terms) {
    const heavy = mark.occurrence === hovered;
    context.fillStyle = heavy ? palette.text : palette.secondary;
    const inset = Math.min(1, mark.width / 4);
    underlineAt(context, mark.x + inset, mark.baseline, mark.width - 2 * inset, heavy ? 2 : 1, pixels);
  }
}

/**
 * The underlines of the web addresses in a node's text that open (#1038,
 * CS6; DATUM's "An address out of the product"): 1 CSS px at baseline + 2px
 * in the text's own colour, as another package's name, on every line the
 * address is on; the one under the pointer 2px, all its lines at once. Far
 * out, where text is too small to read, none. A Solution's ID that opens
 * its evidence (#2019) is a link in the identifier's colour.
 */
function drawLinks(context: CanvasRenderingContext2D, node: DiagramNode, palette: Palette, marks: Marks, pixels: Pixels) {
  const key = drawnKey(node);
  const links = marks.links?.open.get(key);
  if (!links) return;
  const hovered = marks.links?.hovered?.node === key ? marks.links.hovered.occurrence : null;
  const identifiers = new Set(node.text.filter((line) => line.role === 'identifier').map((line) => line.baseline));
  for (const { mark } of links) {
    // Each by its own size: an ID's is smaller than a statement's.
    if (mark.size * pixels.scale < SMALLEST_TEXT_PX) continue;
    context.fillStyle = identifiers.has(mark.baseline) ? palette.secondary : palette.text;
    underlineAt(context, mark.x, mark.baseline, mark.width, mark.occurrence === hovered ? 2 : 1, pixels);
  }
}

/**
 * The web address under the canvas point that opens: on its glyphs' stretch
 * of a line, the line box, never the node's padding. Null where the text is
 * too small to read.
 */
export function hitLink(diagram: Diagram, viewport: Viewport, open: OpenLinks, x: number, y: number): LinkHit | null {
  const node = hitTest(diagram, viewport, x, y);
  const links = node ? open.get(drawnKey(node)) : undefined;
  if (!node || !links || links.length === 0) return null;
  const point = toDiagram(viewport, x, y);
  const link = links.find(
    ({ mark }) =>
      mark.size * viewport.scale >= SMALLEST_TEXT_PX &&
      point.x >= mark.x && point.x <= mark.x + mark.width && point.y >= mark.baseline - mark.size && point.y <= mark.baseline + mark.size * 0.4,
  );
  return link ? { node: drawnKey(node), link } : null;
}

/** How far from a term a finger may land and still open it (#1587): a line of text is lower than a finger is wide. */
export const TOUCH_REACH_PX = 10;

/**
 * The use of a term under the canvas point: on a mark's stretch of its line,
 * the whole line box, or the nearest within `reach` CSS px of it. Null where
 * the text is too small to read, or on no use.
 */
export function hitTerm(diagram: Diagram, viewport: Viewport, x: number, y: number, reach = 0): TermHit | null {
  const node = hitTest(diagram, viewport, x, y);
  if (!node || node.terms.length === 0) return null;
  if (node.terms[0].size * viewport.scale < SMALLEST_TEXT_PX) return null;
  const point = toDiagram(viewport, x, y);
  // How far the point is outside each box, in CSS px; the nearest within reach.
  const outside = (at: number, from: number, to: number) => Math.max(from - at, 0, at - to) * viewport.scale;
  let mark: TermMark | null = null;
  let nearest = reach;
  for (const each of node.terms) {
    const away = Math.max(outside(point.x, each.x, each.x + each.width), outside(point.y, each.baseline - each.size, each.baseline + each.size * 0.4));
    if (away < nearest || (away === nearest && mark === null)) [mark, nearest] = [each, away];
  }
  return mark ? { node: node.id, mark } : null;
}

/** A mark's stretch of its line, in CSS px of the canvas. */
export function termBox(mark: Pick<TermMark, 'x' | 'baseline' | 'width' | 'size'>, viewport: Viewport): Rect {
  return {
    x: mark.x * viewport.scale + viewport.offsetX,
    y: (mark.baseline - mark.size) * viewport.scale + viewport.offsetY,
    width: mark.width * viewport.scale,
    height: mark.size * 1.4 * viewport.scale,
  };
}

/**
 * The identifier as it fits `room` px: whole, or its start and an ellipsis.
 * Shown as `[Module]G1` (MX22), the module goes first, so what tells the
 * node from the others of its module stays. Only what is drawn is cut; the
 * identifier itself is not changed.
 */
export function fitIdentifier(text: string, room: number, measure: (text: string) => number): string {
  if (measure(text) <= room) return text;
  const identifier = /^\[[^\]]*\](.+)$/.exec(text)?.[1];
  if (identifier !== undefined) return fitIdentifier(identifier, room, measure);
  const characters = Array.from(text);
  let [low, high] = [0, characters.length];
  while (low < high) {
    const middle = Math.ceil((low + high) / 2);
    if (measure(`${characters.slice(0, middle).join('')}…`) <= room) low = middle;
    else high = middle - 1;
  }
  return low === 0 ? '' : `${characters.slice(0, low).join('')}…`;
}

/**
 * Zoomed far out: the identifier alone, centred, at metadata size on screen;
 * smaller, down to 9 px, in a node too narrow for it; and past that, its
 * start and an ellipsis. A node is never left blank while its identifier's
 * first characters fit.
 */
/** Whether the node is drawn far out: its text too small to read, only its identifier drawn. */
function isFar(node: DiagramNode, scale: number): boolean {
  const sized = node.text.find((line) => line.role !== 'identifier' && line.role !== 'package') ?? node.text[0];
  return sized !== undefined && sized.size * scale < SMALLEST_TEXT_PX;
}

function drawFarIdentifier(context: CanvasRenderingContext2D, node: DiagramNode, palette: Palette, families: Families, scale: number) {
  const identifier = node.text.find((line) => line.role === 'identifier');
  if (!identifier) return;
  // An away element's identifier stays above its compartment's line.
  const outline = node.shape.rect;
  const rect = node.away ? { ...outline, height: node.away.divider - outline.y } : outline;
  const room = rect.width * 0.9;
  const fontAt = (px: number) => `400 ${px / scale}px ${families.identifier}`;
  context.font = fontAt(FAR_IDENTIFIER_PX);
  const whole = context.measureText(identifier.text).width;
  const px = whole > room ? Math.max(FAR_IDENTIFIER_MIN_PX, (FAR_IDENTIFIER_PX * room) / whole) : FAR_IDENTIFIER_PX;
  if (px / scale > rect.height * 0.9) return;
  context.font = fontAt(px);
  const text = fitIdentifier(identifier.text, room, (candidate) => context.measureText(candidate).width);
  if (!text) return;
  const width = context.measureText(text).width;
  context.fillStyle = palette.text;
  context.textBaseline = 'middle';
  context.fillText(text, rect.x + (rect.width - width) / 2, rect.y + rect.height / 2);
  context.textBaseline = 'alphabetic';
}

/**
 * The view moved so that `bounds` (diagram units) is wholly in a canvas of
 * `width` × `height` CSS px, or `viewport` itself when it already is. The
 * zoom stays, and the view moves no further than it must: on an axis where
 * the bounds are out of view they are brought in to the fit's margin from
 * the nearer edge, and centred where they are too large for that. A centred
 * node pushed the others of a small diagram off the canvas (#765).
 */
export function reveal(viewport: Viewport, bounds: Rect, width: number, height: number): Viewport {
  const left = bounds.x * viewport.scale + viewport.offsetX;
  const top = bounds.y * viewport.scale + viewport.offsetY;
  const [shownWidth, shownHeight] = [bounds.width * viewport.scale, bounds.height * viewport.scale];
  if (left >= 0 && top >= 0 && left + shownWidth <= width && top + shownHeight <= height) return viewport;
  // How far the view moves on one axis to show `size` at `start` in `room`.
  const by = (start: number, size: number, room: number) => {
    if (start >= 0 && start + size <= room) return 0;
    if (size > room - 2 * FIT_MARGIN) return (room - size) / 2 - start;
    return start < 0 ? FIT_MARGIN - start : room - FIT_MARGIN - (start + size);
  };
  return {
    ...viewport,
    offsetX: viewport.offsetX + by(left, shownWidth, width),
    offsetY: viewport.offsetY + by(top, shownHeight, height),
  };
}

/**
 * The view moved so that a node laid out again from `before` to `after`
 * (diagram units) stays where it was on the screen. The zoom stays.
 */
export function keepInPlace(viewport: Viewport, before: Rect, after: Rect): Viewport {
  return {
    ...viewport,
    offsetX: viewport.offsetX + (before.x - after.x) * viewport.scale,
    offsetY: viewport.offsetY + (before.y - after.y) * viewport.scale,
  };
}

/**
 * The node a view is kept on as its diagram is laid out again (#1690): the
 * one selected, of a shared leaf's copies the one under `under`, while any of
 * it is in view; else the node nearest the view's centre.
 */
export function nodeInPlace(diagram: Diagram, viewport: Viewport, size: { width: number; height: number }, selected: string | null, under: string | null): DiagramNode | undefined {
  const { scale, offsetX, offsetY } = viewport;
  const left = ({ x }: Rect) => x * scale + offsetX;
  const top = ({ y }: Rect) => y * scale + offsetY;
  const chosen = selected === null ? undefined : drawnNode(diagram, selected, under);
  if (chosen) {
    const { bounds } = chosen;
    const inView = left(bounds) < size.width && left(bounds) + bounds.width * scale > 0 && top(bounds) < size.height && top(bounds) + bounds.height * scale > 0;
    if (inView) return chosen;
  }
  let nearest: DiagramNode | undefined;
  let least = Infinity;
  for (const node of diagram.nodes) {
    const across = left(node.bounds) + (node.bounds.width * scale) / 2 - size.width / 2;
    const down = top(node.bounds) + (node.bounds.height * scale) / 2 - size.height / 2;
    const distance = across * across + down * down;
    if (distance < least) {
      least = distance;
      nearest = node;
    }
  }
  return nearest;
}
