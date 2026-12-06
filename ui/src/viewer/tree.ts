// The diagram read as a tree without a mouse (DX13 of
// docs/roadmap/diagram-export.md): the outline's rows, depth first, as the
// Argument Navigator nests them, a node under a second parent a reference
// (SP8). The keys of the APG's tree view move between them: one tab stop,
// arrows within. A row folded hides what is under it from the keys.

import type { Row } from './data';

/** Whether the row at `at` has rows under it: a reference never has. */
export function hasChildren(rows: readonly Row[], at: number): boolean {
  return !rows[at].reference && at + 1 < rows.length && rows[at + 1].level > rows[at].level;
}

/** The row `at` is under, or null for a root. */
export function parentOf(rows: readonly Row[], at: number): number | null {
  for (let j = at - 1; j >= 0; j--) if (rows[j].level < rows[at].level) return j;
  return null;
}

/** The rows the keys reach, in order: none under a folded row. */
export function reachable(rows: readonly Row[], folded: ReadonlySet<number>): number[] {
  const out: number[] = [];
  let under = Infinity;
  rows.forEach((row, at) => {
    if (row.level > under) return;
    under = Infinity;
    out.push(at);
    if (folded.has(at) && hasChildren(rows, at)) under = row.level;
  });
  return out;
}

/** `folded` with every row above `at` unfolded, so the keys reach it: the same set when none was folded. */
export function unfoldTo(rows: readonly Row[], folded: ReadonlySet<number>, at: number): ReadonlySet<number> {
  let next: Set<number> | null = null;
  for (let parent = parentOf(rows, at); parent !== null; parent = parentOf(rows, parent)) {
    if (!folded.has(parent)) continue;
    next ??= new Set(folded);
    next.delete(parent);
  }
  return next ?? folded;
}

/** The row's place among the rows beside it, as `aria-posinset` and `aria-setsize` say it. */
export function placeOf(rows: readonly Row[], at: number): { position: number; size: number } {
  const parent = parentOf(rows, at);
  const level = rows[at].level;
  let position = 0;
  let size = 0;
  for (let j = parent === null ? 0 : parent + 1; j < rows.length; j++) {
    if (parent !== null && rows[j].level <= rows[parent].level) break;
    if (rows[j].level !== level) continue;
    size += 1;
    if (j <= at) position += 1;
  }
  return { position, size };
}

export type TreeKey = 'ArrowDown' | 'ArrowUp' | 'ArrowRight' | 'ArrowLeft' | 'Home' | 'End';

export function isTreeKey(key: string): key is TreeKey {
  return ['ArrowDown', 'ArrowUp', 'ArrowRight', 'ArrowLeft', 'Home', 'End'].includes(key);
}

/**
 * Where `key` takes the focus from the row `at`, and the rows folded after:
 * Down and Up to the next and previous row reached, Home and End to the
 * first and last; Right unfolds a folded row, else goes to its first row;
 * Left folds an unfolded row, else goes to the row it is under.
 */
export function step(rows: readonly Row[], shown: ReadonlySet<number>, at: number, key: TreeKey): { at: number; folded: ReadonlySet<number> } {
  // A row under a folded one (a faint node clicked) is unfolded to first.
  const folded = unfoldTo(rows, shown, at);
  const order = reachable(rows, folded);
  const here = order.indexOf(at);
  switch (key) {
    case 'ArrowDown':
      return { at: order[Math.min(here + 1, order.length - 1)] ?? at, folded };
    case 'ArrowUp':
      return { at: order[Math.max(here - 1, 0)] ?? at, folded };
    case 'Home':
      return { at: order[0] ?? at, folded };
    case 'End':
      return { at: order[order.length - 1] ?? at, folded };
    case 'ArrowRight': {
      if (!hasChildren(rows, at)) return { at, folded };
      if (folded.has(at)) {
        const next = new Set(folded);
        next.delete(at);
        return { at, folded: next };
      }
      return { at: at + 1, folded };
    }
    case 'ArrowLeft': {
      if (hasChildren(rows, at) && !folded.has(at)) return { at, folded: new Set(folded).add(at) };
      return { at: parentOf(rows, at) ?? at, folded };
    }
  }
}

/** The nodes no reached row shows: what folding hides, to be shown faint. */
export function hiddenNodes(rows: readonly Row[], folded: ReadonlySet<number>): Set<number> {
  const shown = new Set(reachable(rows, folded).map((at) => rows[at].node));
  return new Set(rows.map((row) => row.node).filter((node) => !shown.has(node)));
}
