// A polygon grown or shrunk with its sides kept parallel: the focus ring's
// and a selected node's line inside (#1391) on the canvas, and the
// interactive page's selection (ui/src/viewer/doubled.ts), which shares it
// and so imports nothing.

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
