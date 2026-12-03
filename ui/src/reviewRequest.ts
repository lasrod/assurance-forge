// Asking the user's own agent to review (milestone 5, step 2, DL16 of
// docs/roadmap/milestone-5-desktop-link.md): which nodes a request covers,
// what it covers in words, and how far it has come. The page records the
// request, shows it in the Review tab and on the diagram, and hands it to
// the shell; an agent reads it with `review_request` when the user asks it
// to in its chat. Assurance Forge calls no AI itself (RA1).

import type { OutlineRow, Review, ReviewAsk, ReviewScope } from './core/Core';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type Row = Pick<OutlineRow, 'id' | 'level' | 'reference'>;

/**
 * The nodes under `id`, as the Argument Navigator nests them, in its order:
 * the rows nested under the node's own row, and for a node listed there as a
 * reference to its own row elsewhere (SP8), that node and what is under it.
 * Each once, never `id` itself.
 */
export function nodesUnder(rows: readonly Row[], id: string): string[] {
  const own = new Map<string, number>();
  rows.forEach((row, index) => {
    if (!row.reference && !own.has(row.id)) own.set(row.id, index);
  });
  const found = new Set<string>();
  const visit = (node: string) => {
    const start = own.get(node);
    if (start === undefined) return;
    const level = rows[start]!.level;
    for (let index = start + 1; index < rows.length && rows[index]!.level > level; index += 1) {
      const row = rows[index]!;
      if (row.id === id || found.has(row.id)) continue;
      found.add(row.id);
      if (row.reference) visit(row.id);
    }
  };
  visit(id);
  // In the navigator's order: by each node's own row.
  return [...found].sort((a, b) => (own.get(a) ?? Infinity) - (own.get(b) ?? Infinity));
}

/** Every node of the case, once, in the Argument Navigator's order. */
export function wholeCase(rows: readonly Row[]): string[] {
  return [...new Set(rows.filter((row) => !row.reference).map((row) => row.id))];
}

/** The nodes a request of `scope` about `id` covers, in the argument's order: the element chosen first. */
export function requestNodes(rows: readonly Row[], id: string, scope: ReviewScope): string[] {
  switch (scope) {
    case 'element':
      return [id];
    case 'branch':
      return [id, ...nodesUnder(rows, id)];
    case 'case':
      return wholeCase(rows);
  }
}

/** The request's id: `R1`, `R2`, …, one more each time the page asks. */
export function requestId(number: number): string {
  return `R${number}`;
}


/**
 * What a request covers, in words, as the Review tab names it: "Goal G2",
 * "Goal G2 and the 5 under it", or "the whole case". `node` is the element
 * chosen, as the interface names it.
 */
export function requestWhat(ask: Pick<ReviewAsk, 'scope' | 'nodes'>, node: string, t: T): string {
  switch (ask.scope) {
    case 'element':
      return node;
    case 'branch': {
      const count = ask.nodes.length - 1;
      return t(count === 1 ? 'reviewRequestBranchOne' : 'reviewRequestBranch', { node, count });
    }
    case 'case':
      return t('reviewRequestCase');
  }
}

/** How far a request has come: its nodes checked, of those that can be. */
export interface RequestProgress {
  /** The nodes of the request that can be reviewed, in its order. */
  nodes: string[];
  /** Those of them checked since the request was made. */
  checked: Set<string>;
  /** Every node that can be is checked. */
  done: boolean;
}

/**
 * Which nodes of `ask` are checked: a node with a pass marked as having
 * found nothing, or a finding filed on it, at or after the request was
 * made, by anyone. A node in `unreviewable` (one with no review profile,
 * as a neutral node) is left out, since no packet is of it.
 */
export function requestProgress(
  ask: Pick<ReviewAsk, 'nodes' | 'at'>,
  review: Pick<Review, 'findings' | 'marks'> | null,
  unreviewable: ReadonlySet<string> = new Set(),
): RequestProgress {
  const since = new Set<string>();
  for (const mark of review?.marks ?? []) if (mark.at >= ask.at) since.add(mark.node.id);
  for (const finding of review?.findings ?? []) if (finding.filedAt >= ask.at) since.add(finding.node.id);
  const nodes = ask.nodes.filter((node) => !unreviewable.has(node));
  const checked = new Set(nodes.filter((node) => since.has(node)));
  return { nodes, checked, done: nodes.length > 0 && checked.size === nodes.length };
}
