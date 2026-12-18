// What the canvas and the interactive page (ui/src/viewer/doubled.ts) share
// of a selected node's doubled outline (#1391), and so import nothing: a
// polygon grown or shrunk with its sides kept parallel, the focus ring's and
// the line inside's, and the one rule for when the line inside is drawn.

/**
 * The ground af-layout keeps between a node's outline and its text, in the
 * drawing's units (`PADDING` in crates/af-layout/src/layout.rs).
 */
export const TEXT_PADDING = 10;
/** The ground kept between the line inside an outline and the node's text, in CSS px. */
const TEXT_CLEAR = 1;

/**
 * Whether the line inside a selected node's outline stays clear of its
 * text at `scale` CSS px to a unit: `inner`, the CSS px from the outline's
 * middle to the line's inner side, and 1px of ground, within the padding
 * af-layout keeps. Zoomed out further, the padding is thinner on screen than
 * the doubled line, which would run through the text: a heavy outline is
 * drawn instead.
 */
export function clearOfText(inner: number, scale: number): boolean {
  return inner + TEXT_CLEAR <= TEXT_PADDING * scale + 1e-9;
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
