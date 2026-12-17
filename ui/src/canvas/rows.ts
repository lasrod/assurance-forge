// The canvas's items for the keyboard and a screen reader (#1293): the
// outline's rows, the rows the Argument Navigator lists, in its order. The
// layout is built from the same tree, so the order and the picture agree
// (DATUM decision 0023, point 7: the Tree's keys over one item per node).

import type { Diagram, DiagramNode, OutlineRow } from '../core/Core';
import { edgeKey, type Viewport } from './draw';

/** One of the canvas's items: an outline row, with what the Tree's keys and a screen reader need of it. */
export interface CanvasRow {
  /** The SACM id of its node. */
  node: string;
  /**
   * What tells it from the node's other rows: the node's id for its own row,
   * and, for a reference row (SP8), the node's id after its parent's, as
   * the Navigator's tree values are.
   */
  key: string;
  level: number;
  /** The row it is listed under, by index, or null for a root. */
  parent: number | null;
  /** The node it is listed under, or null for a root. */
  under: string | null;
  /** Its place among its parent's rows, from 1, and how many they are. */
  position: number;
  siblings: number;
  /** Rows are listed under it. */
  branch: boolean;
  /** The node again, under another of its parents (SP8). */
  reference: boolean;
  /**
   * The line that places the row under its parent, by `edgeKey`, or null
   * for a root (#1291): Alt+↑ selects it. Every line drawn is one row's.
   */
  line: string | null;
  /** The outline's row, or null for a node drawn that the outline does not list (the architecture view's symbols). */
  row: OutlineRow | null;
}

/**
 * A reference row's key, as `outline.ts` makes its tree value: its parent's
 * id, the relationship of the line it is listed by and the node's id, each
 * after a space. The line tells apart two rows of one node under one parent
 * (#1291: a challenger of a node and of the line into it).
 */
const referenceKey = (parent: string, relationship: string, id: string) => ` ${parent} ${relationship} ${id}`;

/**
 * The canvas's rows: the outline's rows whose node the diagram draws, in
 * the outline's order, then, as roots, any node drawn that no row lists (the
 * architecture view draws modules, which the argument's outline does not).
 *
 * A module's diagram may draw a node without its parent, as the end of a
 * line from a node of its own (#1291). A row whose node is not drawn is left
 * out alone: a drawn row under it is a root, as the diagram draws no line to
 * it from there, and the rows under that come with it, each under its
 * parent by its own line, so Alt+↑ reaches every line drawn. A reference row
 * under it is left out: it is listed only for a line that is not drawn.
 */
export function canvasRows(outline: readonly OutlineRow[], diagram: Diagram | null): CanvasRow[] {
  if (!diagram) return [];
  const drawn = new Set(diagram.nodes.map((node) => node.id));
  // A row's line only where this diagram draws it: a module's diagram may
  // draw both ends of another module's line, and not the line (#1291).
  const lines = new Set(diagram.edges.map(edgeKey));
  const rows: CanvasRow[] = [];
  // The open ancestors of the outline row being read, outermost first: each
  // one's level in the outline, and its index among the rows, or null for
  // one not drawn.
  const path: { level: number; index: number | null }[] = [];
  for (const row of outline) {
    while (path.length > 0 && path[path.length - 1]!.level >= row.level) path.pop();
    const above = path.length > 0 ? path[path.length - 1]! : null;
    const shown = drawn.has(row.id) && !(row.reference && above !== null && above.index === null);
    if (!shown) {
      path.push({ level: row.level, index: null });
      continue;
    }
    const parent = above?.index ?? null;
    const under = parent === null ? null : rows[parent]!.node;
    const index = rows.length;
    rows.push({
      node: row.id,
      key: row.reference && under !== null ? referenceKey(under, row.line?.relationship ?? '', row.id) : row.id,
      level: parent === null ? 1 : rows[parent]!.level + 1,
      parent,
      under,
      position: 0,
      siblings: 0,
      branch: false,
      reference: row.reference,
      line: parent !== null && row.line && lines.has(edgeKey(row.line)) ? edgeKey(row.line) : null,
      row,
    });
    if (parent !== null) rows[parent]!.branch = true;
    path.push({ level: row.level, index });
  }
  const listed = new Set(rows.map((row) => row.node));
  for (const node of diagram.nodes) {
    if (listed.has(node.id)) continue;
    listed.add(node.id);
    rows.push({ node: node.id, key: node.id, level: 1, parent: null, under: null, position: 0, siblings: 0, branch: false, reference: false, line: null, row: null });
  }
  // Each row's place among its siblings.
  const children = new Map<number | null, number[]>();
  rows.forEach((row, index) => {
    const list = children.get(row.parent);
    if (list) list.push(index);
    else children.set(row.parent, [index]);
  });
  for (const list of children.values()) {
    list.forEach((index, at) => {
      rows[index]!.position = at + 1;
      rows[index]!.siblings = list.length;
    });
  }
  return rows;
}

/**
 * The active row: the one `active` names while its node is the one
 * selected, else the selected node's own row, else none (a line selected,
 * or nothing). A node has two rows where it has a second parent: both
 * select it, and the one moved to stays active.
 */
export function activeRow(rows: readonly CanvasRow[], selected: string | null, active: string | null): number | null {
  if (selected === null) return null;
  let own: number | null = null;
  for (let index = 0; index < rows.length; index += 1) {
    const row = rows[index]!;
    if (row.node !== selected) continue;
    if (active !== null && row.key === active) return index;
    if (own === null && !row.reference) own = index;
  }
  return own;
}

/**
 * The line a node's menu offers to select (#1291), as Alt+↑ would: that of
 * the row `active` names while it is the node's, else of the node's own
 * row. Null for a root, among them a node whose parent this diagram does
 * not draw, as in a module's diagram.
 */
export function rowLine(rows: readonly CanvasRow[], node: string, active: string | null): string | null {
  const index = activeRow(rows, node, active);
  return index === null ? null : rows[index]!.line;
}

/**
 * Whether the row the canvas made active, `key`, stays active once the
 * selection becomes `selected`: while its node or its line is the one
 * selected, and never with nothing selected (#1293, #1291).
 */
export function keyKept(rows: readonly CanvasRow[], key: string, selected: string | null): boolean {
  if (selected === null) return false;
  const keyed = rows.find((row) => row.key === key);
  return keyed !== undefined && (keyed.node === selected || keyed.line === selected);
}

/** The row whose line is selected (#1291), or null: a line is one row's, so selecting it makes that row active. */
export function lineRow(rows: readonly CanvasRow[], selected: string | null): number | null {
  if (selected === null) return null;
  const index = rows.findIndex((row) => row.line === selected);
  return index < 0 ? null : index;
}

/** What a key moves to among the rows. */
export type RowMove = 'next' | 'previous' | 'child' | 'parent' | 'first' | 'last';

/**
 * Alt+↑ and Alt+↓ (#1291): from a row's node to the line that places it, and
 * back; ⌥ with the arrow on macOS. Null for any other key.
 */
export function lineMove(event: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'ctrlKey' | 'metaKey' | 'altKey'>): 'line' | 'node' | null {
  if (!event.altKey || event.shiftKey || event.ctrlKey || event.metaKey) return null;
  return event.key === 'ArrowUp' ? 'line' : event.key === 'ArrowDown' ? 'node' : null;
}

/** The Tree's key for each move, as DATUM's Tree and the contract's "Diagram canvas" row give them; null for any other key. */
export function rowMove(event: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'ctrlKey' | 'metaKey' | 'altKey'>): RowMove | null {
  if (event.shiftKey || event.ctrlKey || event.metaKey || event.altKey) return null;
  switch (event.key) {
    case 'ArrowDown':
      return 'next';
    case 'ArrowUp':
      return 'previous';
    // Not mirrored for a right-to-left language: the canvas draws GSN top down.
    case 'ArrowRight':
      return 'child';
    case 'ArrowLeft':
      return 'parent';
    case 'Home':
      return 'first';
    case 'End':
      return 'last';
    default:
      return null;
  }
}

/**
 * The row a move goes to from `from`, or null where it goes nowhere: past
 * the last row, to the child of a leaf, to the parent of a root. With no
 * row active, every move goes to the first row, End to the last.
 */
export function moveRow(rows: readonly CanvasRow[], from: number | null, move: RowMove): number | null {
  if (rows.length === 0) return null;
  if (from === null) return move === 'last' ? rows.length - 1 : 0;
  switch (move) {
    case 'next':
      return from + 1 < rows.length ? from + 1 : null;
    case 'previous':
      return from > 0 ? from - 1 : null;
    case 'child':
      // The canvas has no closed branches: → goes to the first child row.
      return rows[from]!.branch ? from + 1 : null;
    case 'parent':
      return rows[from]!.parent;
    case 'first':
      return 0;
    case 'last':
      return rows.length - 1;
  }
}

/** How long typed letters make one search, in milliseconds, as in DATUM's Tree. */
export const TYPEAHEAD_MS = 500;

/**
 * Whether a key is typed for the typeahead: one letter or digit, with no
 * modifier but Shift. Never + − or Space, which the view and the Tree keep.
 */
export function typedCharacter(event: Pick<KeyboardEvent, 'key' | 'ctrlKey' | 'metaKey' | 'altKey'>): string | null {
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  return event.key.length === 1 && /[\p{L}\p{N}]/u.test(event.key) ? event.key : null;
}

/**
 * The next row after `from`, round to the start, whose text or identifier
 * begins with `typed`, ignoring case; `from` itself only when the search
 * is one letter long and nothing else matches. `text` gives a row's text
 * and identifier.
 */
export function typeahead(rows: readonly CanvasRow[], from: number | null, typed: string, text: (row: CanvasRow) => readonly string[]): number | null {
  if (typed === '' || rows.length === 0) return null;
  const wanted = typed.toLocaleLowerCase();
  const matches = (index: number) => text(rows[index]!).some((each) => each.toLocaleLowerCase().startsWith(wanted));
  // A search of more than one letter may stay on the row it has found.
  const start = from === null ? 0 : typed.length > 1 ? from : from + 1;
  for (let step = 0; step < rows.length; step += 1) {
    const index = (start + step) % rows.length;
    if (matches(index)) return index;
  }
  return null;
}

/** The nodes drawn, by SACM id: a shared leaf's copies (#996) together. */
export type Shapes = ReadonlyMap<string, readonly DiagramNode[]>;

/** The nodes drawn, by SACM id, so that finding a row's is not a search of the whole diagram. */
export function shapesOf(diagram: Diagram): Shapes {
  const shapes = new Map<string, DiagramNode[]>();
  for (const node of diagram.nodes) {
    const list = shapes.get(node.id);
    if (list) list.push(node);
    else shapes.set(node.id, [node]);
  }
  return shapes;
}

/** The node drawn for a row: the copy of a shared leaf under the row's parent (#996), else the node itself. */
export function rowShape(shapes: Shapes, row: CanvasRow): DiagramNode | undefined {
  const copies = shapes.get(row.node);
  if (!copies) return undefined;
  return copies.find((node) => node.copyUnder === row.under) ?? copies.find((node) => node.copyUnder === null) ?? copies[0];
}

/** The most items the canvas puts in the page at once, besides the active one. */
export const MOST_ITEMS = 300;

/**
 * The rows whose item is in the page (windowing, DATUM decision 0043): those
 * drawn in view, at most `most`, the nearest the view's centre where more
 * are in view, as when zoomed far out; with none in view, the one nearest
 * it; and the active row always. So the tree is never empty while it has
 * rows, and each item has its level, place and count, so a screen reader
 * reads a part of the tree right.
 */
export function rowsInView(
  shapes: Shapes,
  rows: readonly CanvasRow[],
  viewport: Viewport | null,
  size: { width: number; height: number },
  active: number | null,
  most = MOST_ITEMS,
): number[] {
  let shown: number[] = [];
  if (viewport && size.width > 0 && size.height > 0) {
    const left = -viewport.offsetX / viewport.scale;
    const top = -viewport.offsetY / viewport.scale;
    const right = left + size.width / viewport.scale;
    const bottom = top + size.height / viewport.scale;
    const middle = { x: (left + right) / 2, y: (top + bottom) / 2 };
    const inView: Array<{ index: number; distance: number }> = [];
    let nearest: { index: number; distance: number } | null = null;
    for (let index = 0; index < rows.length; index += 1) {
      const shape = rowShape(shapes, rows[index]!);
      if (!shape) continue;
      const { x, y, width, height } = shape.bounds;
      const distance = Math.hypot(x + width / 2 - middle.x, y + height / 2 - middle.y);
      if (x + width < left || x > right || y + height < top || y > bottom) {
        if (!nearest || distance < nearest.distance) nearest = { index, distance };
        continue;
      }
      inView.push({ index, distance });
    }
    const kept = inView.length > most ? [...inView].sort((a, b) => a.distance - b.distance).slice(0, most) : inView;
    shown = kept.length > 0 ? kept.map((each) => each.index) : nearest ? [nearest.index] : [];
    shown.sort((a, b) => a - b);
  }
  if (active !== null && !shown.includes(active)) {
    shown.push(active);
    shown.sort((a, b) => a - b);
  }
  return shown;
}
