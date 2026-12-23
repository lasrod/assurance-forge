// The selection on the interactive page's drawing (#1391), as the
// application's canvas draws it (ui/src/canvas/draw.ts): the node's outline
// doubled, a second 1px line 1px inside it, so the selection differs by
// pattern and not by colour alone, every line stays 1px and the node's
// footprint does not change (DATUM decisions/0023 point 3, its issue 256).
// A choice's solid diamond would show no line inside it: its second line is
// 1px outside it instead, as on the canvas (point 2, its issue 290; #1425).
// Pure geometry from the drawing's own shape element: the viewer places it,
// and places it again as the zoom changes, since its lines are 1px on the
// screen. The drawing's own outline is 1 unit wide, so wider than 1px above
// 100%: the line inside keeps 1px of ground from its inner edge.

import { clearOfText, insideClearance, LAYOUT, outsetPolygon, type Inside } from '../canvas/outset';

/**
 * An SVG element to draw: its tag and attributes; whether it is a choice's
 * ring, the second line outside its diamond; whether it is 2px, the outline
 * of a shape too small for a line inside, or a 1px line; and dashed.
 */
export interface Mark {
  tag: 'rect' | 'ellipse' | 'polygon' | 'path';
  attributes: Record<string, string>;
  ring?: true;
  heavy?: true;
  dashed?: true;
}

/**
 * From the outline's middle to the line inside's, in units of the drawing
 * at `scale`: half the drawn outline (1 unit, at least 1px), 1px of ground,
 * half the 1px line.
 */
export function inset(scale: number): number {
  return (Math.max(1, scale) / 2 + 1 + 0.5) / scale;
}

/** A choice's ring's width, the ground between it and the diamond's drawn edge, and between it and the choice's label, in CSS px, as the canvas's `CHOICE_RING`. */
export const RING = { width: 1, gap: 1, label: 2 };
/** The least a shape is on screen, each way, to be drawn doubled: as the canvas. */
const LEAST = 8;

const number = (value: number) => String(Math.round(value * 1000) / 1000);
const pointsOf = (text: string) =>
  text
    .trim()
    .split(/\s+/)
    .map((pair) => pair.split(',').map(Number))
    .map(([x, y]) => ({ x, y }));
const written = (points: { x: number; y: number }[]) => points.map((point) => `${number(point.x)},${number(point.y)}`).join(' ');

/** The points of a path of straight lines, `M x,y L x,y …`. */
function pathPoints(d: string): { x: number; y: number }[] {
  const values = (d.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number);
  const points: { x: number; y: number }[] = [];
  for (let index = 0; index + 1 < values.length; index += 2) points.push({ x: values[index], y: values[index + 1] });
  return points;
}

/**
 * The closed convex polygon `points` with what lies right of `limit` cut
 * away, as an open line round the rest, from where it enters to where it
 * leaves; null when none of it is right of `limit`.
 */
function cutBefore(points: readonly { x: number; y: number }[], limit: number): { x: number; y: number }[] | null {
  const start = points.findIndex((point) => point.x > limit);
  if (start < 0) return null;
  const count = points.length;
  const line: { x: number; y: number }[] = [];
  for (let step = 0; step < count; step += 1) {
    const a = points[(start + step) % count];
    const b = points[(start + step + 1) % count];
    const [inA, inB] = [a.x <= limit, b.x <= limit];
    if (inA) line.push(a);
    if (inA !== inB) {
      const t = (limit - a.x) / (b.x - a.x);
      line.push({ x: limit, y: a.y + (b.y - a.y) * t });
    }
  }
  return line;
}

/**
 * Whether a shape `width` by `height` units has room at `scale` for the line
 * inside its outline: more than `LEAST` px each way, and the line clear of
 * what is inside the node, `clearance` units in (`clearOfText`, the canvas's
 * rule): from the outline's middle, half the drawn outline, 1px of ground
 * and the 1px line.
 */
function roomy(width: number, height: number, scale: number, clearance: number): boolean {
  return width * scale > LEAST && height * scale > LEAST && clearOfText(Math.max(1, scale) / 2 + 1 + 1, scale, clearance);
}

/** What a node holds inside its outline, as the drawing shows it; its shape says whether its corners are rounded. */
export type Holds = Omit<Inside, 'rounded'>;
const NOTHING: Holds = { away: false, public: false, connector: false };

/**
 * The box the focus ring is drawn about, its middle, in units of the drawing
 * at `scale`: `box` (a node's bounds, whose outline is drawn 1 unit wide,
 * at least 1px), or the furthest a choice's ring in `marks` reaches past it,
 * then 3px of ground and half the ring's 2px, so the ring stays 3px clear of
 * the outermost mark at every zoom (DATUM decisions/0023, its issue 257).
 */
export function focusBox(box: readonly [number, number, number, number], marks: readonly Mark[], scale: number): [number, number, number, number] {
  let [left, top, right, bottom] = [box[0], box[1], box[0] + box[2], box[1] + box[3]];
  let edge = Math.max(1, scale) / 2;
  for (const mark of marks) {
    if (!mark.ring) continue;
    for (const point of mark.tag === 'polygon' ? pointsOf(mark.attributes.points) : pathPoints(mark.attributes.d)) {
      left = Math.min(left, point.x);
      top = Math.min(top, point.y);
      right = Math.max(right, point.x);
      bottom = Math.max(bottom, point.y);
    }
    edge = Math.max(edge, RING.width / 2);
  }
  const pad = (edge + 3 + 1) / scale;
  return [left - pad, top - pad, right - left + 2 * pad, bottom - top + 2 * pad];
}

/**
 * The marks of a selected node whose shape is the element `tag` with the
 * attributes `attribute` reads, its classes `classes`, at `scale` CSS px to
 * a unit of the drawing: the outline again, which forced colours draw in
 * the selection's colour, and the line inside it; a choice's outline and its ring;
 * the outline alone, 2px, where the shape is too small on screen to hold a
 * line inside, or is not one af-layout draws. A choice's label beside it
 * starting at `label` (its x) is kept clear: the ring is open there, cut
 * `RING.label` short of it, as the canvas cuts it (#1353). `holds` says what
 * the node holds inside its outline besides its text (`insideClearance`).
 */
export function selectionMarks(tag: string, attribute: (name: string) => string | null, classes: string, scale: number, label: number | null = null, holds: Holds = NOTHING): Mark[] {
  if (tag !== 'rect' && tag !== 'ellipse' && tag !== 'polygon' && tag !== 'path') return [];
  // A Context's rounded rectangle, or an away Context's rounded top (two arcs).
  const rounded = (tag === 'rect' && attribute('rx') !== null && Number(attribute('rx')) > 0) || (tag === 'path' && ((attribute('d') ?? '').match(/A/gi) ?? []).length === 2);
  // The public decorator is inside a Goal's, a neutral node's and a Context's outline; outside any other.
  const holdsPublic = holds.public && (tag === 'rect' || rounded);
  const clearance = tag === 'polygon' && classes.split(/\s+/).includes('af-choice') ? LAYOUT.PADDING : insideClearance({ ...holds, public: holdsPublic, rounded });
  const read = (name: string) => Number(attribute(name) ?? 'NaN');
  const names = tag === 'rect' ? ['x', 'y', 'width', 'height', 'rx', 'ry'] : tag === 'ellipse' ? ['cx', 'cy', 'rx', 'ry'] : tag === 'polygon' ? ['points'] : ['d'];
  const outline: Mark = { tag, attributes: {} };
  for (const name of names) {
    const value = attribute(name);
    if (value !== null) outline.attributes[name] = value;
  }
  const kinds = classes.split(/\s+/);
  const d = inset(scale);
  if (tag === 'polygon') {
    const points = pointsOf(attribute('points') ?? '');
    if (points.length < 3 || points.some((point) => !Number.isFinite(point.x) || !Number.isFinite(point.y))) return [outline];
    if (kinds.includes('af-choice')) {
      const away = (Math.max(1, scale) / 2 + RING.gap + RING.width / 2) / scale;
      const ring = outsetPolygon(points, away);
      // The ring's middle stops half its width further back, so no part of its stroke passes the cut.
      const open = label === null ? null : cutBefore(ring, label - (RING.label + RING.width / 2) / scale);
      if (open === null) return [outline, { tag: 'polygon', attributes: { points: written(ring) }, ring: true }];
      return open.length < 2 ? [outline] : [outline, { tag: 'path', attributes: { d: `M${written(open).replaceAll(' ', 'L')}` }, ring: true }];
    }
    const xs = points.map((point) => point.x);
    const ys = points.map((point) => point.y);
    if (!roomy(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys), scale, clearance)) return [{ ...outline, heavy: true }];
    return [outline, { tag: 'polygon', attributes: { points: written(outsetPolygon(points, -d)) } }];
  }
  if (tag === 'rect') {
    const [x, y, width, height] = ['x', 'y', 'width', 'height'].map(read);
    // A neutral node's outline is dashed in the drawing's units: drawn again
    // 1px on the screen its dashes would not meet the drawing's, so its line
    // inside alone, dashed.
    const neutral = kinds.includes('af-neutral');
    if (![x, y, width, height].every(Number.isFinite)) return [];
    // Too small on screen for a line inside: the outline 2px, dashed for a neutral node, as the viewer has no selected fill.
    if (!roomy(width, height, scale, clearance)) return [{ ...outline, heavy: true, ...(neutral ? { dashed: true as const } : {}) }];
    const inner: Mark = { tag: 'rect', attributes: { x: number(x + d), y: number(y + d), width: number(width - 2 * d), height: number(height - 2 * d) } };
    const radius = read('rx');
    if (Number.isFinite(radius)) {
      const vertical = read('ry');
      inner.attributes.rx = number(Math.max(0, radius - d));
      inner.attributes.ry = number(Math.max(0, (Number.isFinite(vertical) ? vertical : radius) - d));
    }
    return neutral ? [{ ...inner, dashed: true }] : [outline, inner];
  }
  if (tag === 'ellipse') {
    const [cx, cy, rx, ry] = ['cx', 'cy', 'rx', 'ry'].map(read);
    if (![cx, cy, rx, ry].every(Number.isFinite)) return [];
    if (!roomy(2 * rx, 2 * ry, scale, clearance)) return [{ ...outline, heavy: true }];
    return [outline, { tag: 'ellipse', attributes: { cx: number(cx), cy: number(cy), rx: number(rx - d), ry: number(ry - d) } }];
  }
  const inner = insidePath(attribute('d') ?? '', d, scale, clearance);
  return inner ? [outline, { tag: 'path', attributes: { d: inner } }] : [{ ...outline, heavy: true }];
}

/**
 * The path `d` drawn `inset` inside: af-layout's two paths (svg.rs), a
 * rounded top (two arcs: an away context) and a dome (one: an away
 * assumption, justification or solution), each its sides and radii `inset`
 * in; null for another path, or one too small on screen.
 */
function insidePath(d: string, inset: number, scale: number, clearance: number): string | null {
  const values = (d.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number);
  const arcs = (d.match(/A/gi) ?? []).length;
  if (arcs === 2 && values.length === 22) {
    // M x,y+r A r,r 0 0 1 x+r,y L R-r,y A r,r 0 0 1 R,y+r L R,B L x,B Z
    const [x, radius, y, right, bottom] = [values[0], values[2], values[8], values[16], values[19]];
    if (!roomy(right - x, bottom - y, scale, clearance)) return null;
    const [l, t, r, b] = [x + inset, y + inset, right - inset, bottom - inset];
    const k = Math.max(0, radius - inset);
    return `M${number(l)},${number(t + k)}A${number(k)},${number(k)} 0 0 1 ${number(l + k)},${number(t)}L${number(r - k)},${number(t)}A${number(k)},${number(k)} 0 0 1 ${number(r)},${number(t + k)}L${number(r)},${number(b)}L${number(l)},${number(b)}Z`;
  }
  if (arcs === 1 && values.length === 13) {
    // M x,y+h A w/2,h 0 0 1 R,y+h L R,B L x,B Z: the semi-ellipse about the same centre.
    const [x, middle, height, right, bottom] = [values[0], values[1], values[3], values[7], values[10]];
    if (!roomy(right - x, bottom - (middle - height), scale, clearance)) return null;
    const [l, r, b] = [x + inset, right - inset, bottom - inset];
    const h = Math.max(0, height - inset);
    return `M${number(l)},${number(middle)}A${number((r - l) / 2)},${number(h)} 0 0 1 ${number(r)},${number(middle)}L${number(r)},${number(b)}L${number(l)},${number(b)}Z`;
  }
  return null;
}
