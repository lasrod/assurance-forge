// What the canvas and the interactive page (ui/src/viewer/doubled.ts) share
// of a selected node's doubled outline (#1391), and so import nothing: a
// polygon grown or shrunk with its sides kept parallel, the focus ring's and
// the line inside's, and the one rule for when the line inside is drawn.

/**
 * af-layout's constants for what it draws inside a node's outline, in the
 * drawing's units, each as named there (crates/af-layout/src/layout/measures.rs, and
 * `BAND_PAD` in architecture.rs); a test holds each to af-layout's value.
 */
export const LAYOUT = {
  /** Between the outline and the text. */
  PADDING: 10,
  /** A Context's corner radius, which narrows its text by as much. */
  CONTEXT_RADIUS: 24,
  /** Above and below an away element's compartment's module label and symbol. */
  COMPARTMENT_PAD: 4,
  /** A public node's decorator, in from its top right (a Goal's, a neutral node's). */
  PUBLIC_INSET: 6,
  /** The public decorator's body and tab. */
  SYMBOL_WIDTH: 14,
  SYMBOL_HEIGHT: 8,
  TAB_WIDTH: 6,
  TAB_HEIGHT: 3,
  /** Above and below an interface connector's label, inside a module symbol. */
  BAND_PAD: 4,
} as const;

/** What a node holds inside its outline that comes nearer it than its text. */
export interface Inside {
  /** Its outline has a Context's rounded corners (a Context, an away Context). */
  rounded: boolean;
  /** An away element: its compartment's label and symbol. */
  away: boolean;
  /** The public decorator, inside a Goal's, a neutral node's or a Context's top right. */
  public: boolean;
  /** An interface connector's label, inside a module symbol (CA11). */
  connector: boolean;
}

/**
 * The public decorator's clearance in a corner of radius `radius` (0 for a
 * square one), inset as af-layout insets it (`public_inside`): the least
 * distance from the outline to a corner of its body or tab.
 */
function publicClearance(radius: number): number {
  const { PUBLIC_INSET, SYMBOL_WIDTH, SYMBOL_HEIGHT, TAB_WIDTH, TAB_HEIGHT } = LAYOUT;
  const inset = radius > 0 ? Math.max(PUBLIC_INSET, radius * (1 - Math.SQRT1_2) + 1) : PUBLIC_INSET;
  // Each corner as its distance in from the right side (u) and down from the top (v).
  const body = { left: inset + SYMBOL_WIDTH, right: inset, top: inset + TAB_HEIGHT, bottom: inset + TAB_HEIGHT + SYMBOL_HEIGHT };
  const tab = { left: inset + SYMBOL_WIDTH, right: inset + SYMBOL_WIDTH - TAB_WIDTH, top: inset, bottom: inset + TAB_HEIGHT };
  let least = Infinity;
  for (const part of [body, tab]) {
    for (const u of [part.left, part.right]) {
      for (const v of [part.top, part.bottom]) {
        // In the corner's quarter circle, from its arc; else from the nearer side.
        least = Math.min(least, u < radius && v < radius ? radius - Math.hypot(radius - u, radius - v) : Math.min(u, v));
      }
    }
  }
  return least;
}

/**
 * The least distance, in the drawing's units, between a node's outline and
 * anything af-layout draws inside it:
 *
 * - its text, `PADDING`; less in a Context's corner, its text narrowed by
 *   half the radius each side (9.86);
 * - an away element's compartment, `COMPARTMENT_PAD` (4);
 * - a public decorator, `PUBLIC_INSET` (6), or in a Context's rounded
 *   corner 3.43;
 * - an interface connector's label, `BAND_PAD` (4).
 *
 * A parallelogram's, an ellipse's and a circle's text keep `PADDING` or
 * more. What is drawn on or outside the outline is not inside it: a
 * connector's square on the edge, which covers the lines under it, the
 * marks below a node (undeveloped, uninstantiated, contract), the off-diagram
 * triangles, an ellipse's or a dome's letter, a reference's tabs, a choice's
 * label, and the problem and review marks. The defeated cross is drawn over
 * everything, the outline and the text as well.
 */
export function insideClearance(inside: Inside): number {
  const { PADDING, CONTEXT_RADIUS, COMPARTMENT_PAD, BAND_PAD } = LAYOUT;
  // A Context's text starts PADDING + CONTEXT_RADIUS / 2 in from its side, PADDING down from its top.
  const corner = CONTEXT_RADIUS - Math.hypot(CONTEXT_RADIUS - (PADDING + CONTEXT_RADIUS / 2), CONTEXT_RADIUS - PADDING);
  let least = inside.rounded ? Math.min(PADDING, corner) : PADDING;
  if (inside.away) least = Math.min(least, COMPARTMENT_PAD);
  if (inside.public) least = Math.min(least, publicClearance(inside.rounded ? CONTEXT_RADIUS : 0));
  if (inside.connector) least = Math.min(least, BAND_PAD);
  return least;
}

/** The ground kept between the line inside an outline and what is inside it, in CSS px. */
const TEXT_CLEAR = 1;

/**
 * Whether the line inside a selected node's outline stays clear of what is
 * drawn inside the node at `scale` CSS px to a unit: `inner`, the CSS px
 * from the outline's middle to the line's inner side, and 1px of ground,
 * within `clearance` (`insideClearance`). Zoomed out further, that ground is
 * thinner on screen than the doubled line, which would run through what is
 * inside: a heavy outline is drawn instead.
 */
export function clearOfText(inner: number, scale: number, clearance: number): boolean {
  return inner + TEXT_CLEAR <= clearance * scale + 1e-9;
}

/** A point in the drawing's units. */
interface Point {
  x: number;
  y: number;
}

/** A convex polygon's corners moved out by `out`, each side kept parallel. */
export function outsetPolygon(points: readonly Point[], out: number): Point[] {
  const count = points.length;
  // Clockwise on the screen, whose y runs down, when the signed area is positive.
  let area = 0;
  for (let index = 0; index < count; index += 1) {
    const a = points[index];
    const b = points[(index + 1) % count];
    area += a.x * b.y - b.x * a.y;
  }
  const sign = area >= 0 ? 1 : -1;
  // Each side's line moved out along its normal.
  const sides = points.map((a, index) => {
    const b = points[(index + 1) % count];
    const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
    const normal = { x: ((b.y - a.y) / length) * sign, y: (-(b.x - a.x) / length) * sign };
    return { a: { x: a.x + normal.x * out, y: a.y + normal.y * out }, b: { x: b.x + normal.x * out, y: b.y + normal.y * out } };
  });
  // Each corner where the lines of its two sides meet.
  return sides.map((side, index) => {
    const before = sides[(index + count - 1) % count];
    const d1 = { x: before.b.x - before.a.x, y: before.b.y - before.a.y };
    const d2 = { x: side.b.x - side.a.x, y: side.b.y - side.a.y };
    const cross = d1.x * d2.y - d1.y * d2.x;
    if (Math.abs(cross) < 1e-9) return side.a;
    const t = ((side.a.x - before.a.x) * d2.y - (side.a.y - before.a.y) * d2.x) / cross;
    return { x: before.a.x + d1.x * t, y: before.a.y + d1.y * t };
  });
}
