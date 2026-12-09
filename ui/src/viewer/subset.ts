// What the kit's element shows of a diagram (X5 of
// docs/roadmap/diagram-export.md, DX12): a node named by the page, and with
// `show` a subset of the nodes, drawn at their places in the whole layout
// with the lines between them, so a page that moves from one subset to the
// next adds nodes without moving the others. The Argument Navigator lists the
// nodes shown, nested as they are under the nearest node shown above them.

import { shownIdentifier, type DiagramNode, type Edge, type Row } from './data';
import { ownerOf } from './links';

/**
 * The node `name` names in `nodes`, or -1: its identifier where that names
 * it alone (as a link does, DX21), its identifier as shown (`[Module]G1`,
 * MX22), or its SACM id.
 */
export function nodeNamed(nodes: readonly DiagramNode[], name: string): number {
  const token = name.trim();
  if (token === '') return -1;
  const owner = ownerOf(nodes, token);
  if (owner >= 0) return owner;
  const shown = nodes.findIndex((node) => node.module !== undefined && shownIdentifier(node) === token);
  if (shown >= 0) return shown;
  return nodes.findIndex((node) => node.id === token);
}

/** The name a page reads for the node at `index`: its identifier where that names it alone, else its SACM id. */
export function nameOf(nodes: readonly DiagramNode[], index: number): string {
  const node = nodes[index];
  const identifier = node.identifier.trim();
  // A shared leaf's copies (#996) are one node: each is named as the first is.
  return identifier !== '' && nodes[nodeNamed(nodes, identifier)]?.id === node.id ? identifier : node.id;
}

/** The names in an attribute's value: separated by spaces or commas. */
export function namesIn(value: string | null): string[] {
  return (value ?? '').split(/[\s,]+/).filter(Boolean);
}

/** The node at `index` and its copies (#996): every node with its SACM id, in the order drawn. */
export function copiesOf(nodes: readonly DiagramNode[], index: number): number[] {
  const id = nodes[index]?.id;
  return nodes.flatMap((node, at) => (node.id === id ? [at] : []));
}

/** Of the node at `index` and its copies (#996), the first `shown` shows, else `index`. */
export function shownCopy(nodes: readonly DiagramNode[], index: number, shown: readonly boolean[]): number {
  return copiesOf(nodes, index).find((at) => shown[at]) ?? index;
}

/**
 * Whether each of `nodes` is shown: every node without `names`, else the
 * nodes they name. A shared leaf's copies (#996) are one node: each copy
 * named is shown under a node shown, and the first is shown where none is.
 */
export function shownNodes(nodes: readonly DiagramNode[], names: readonly string[] | null): boolean[] {
  if (names === null) return nodes.map(() => true);
  const named = nodes.map(() => false);
  for (const name of names) {
    const index = nodeNamed(nodes, name);
    if (index < 0) continue;
    for (const at of copiesOf(nodes, index)) named[at] = true;
  }
  // A node a copy is drawn under is not itself a copy: it has a line from it.
  const parents = new Set(nodes.filter((node, at) => named[at] && node.copyUnder === undefined).map((node) => node.id));
  const shown = nodes.map((node, at) => named[at] && (node.copyUnder === undefined || parents.has(node.copyUnder)));
  nodes.forEach((node, at) => {
    if (!named[at] || node.copyUnder === undefined) return;
    const copies = copiesOf(nodes, at);
    if (!copies.some((copy) => shown[copy])) shown[copies[0]] = true;
  });
  return shown;
}

/**
 * Whether each of `edges` is drawn: a line between two nodes shown, and a
 * challenge of a relationship (a line to a line) from a node shown when the
 * line its arrow is on, the relationship's first, is drawn. Without the
 * edges' ends (data written before X5), every line.
 */
export function shownEdges(edges: readonly Edge[] | undefined, count: number, nodes: readonly DiagramNode[], shown: readonly boolean[]): boolean[] {
  if (!Array.isArray(edges) || edges.length !== count) return Array.from({ length: count }, () => true);
  // A line into a shared leaf ends at the copy under the node it is from (#996).
  const nodeShown = new Map<string, boolean>();
  const copyShown = new Map<string, Map<string, boolean>>();
  nodes.forEach((node, index) => {
    if (node.copyUnder === undefined) nodeShown.set(node.id, shown[index]);
    else copyShown.set(node.id, (copyShown.get(node.id) ?? new Map()).set(node.copyUnder, shown[index]));
  });
  const endShown = (to: string, from: string) => copyShown.get(to)?.get(from) ?? nodeShown.get(to);
  const drawn = edges.map((edge) => !edge.toRelationship && nodeShown.get(edge.from) === true && endShown(edge.to, edge.from) === true);
  // Each relationship's first line, which a challenge of it points at.
  const first = new Map<string, number>();
  edges.forEach((edge, index) => {
    if (!first.has(edge.relationship)) first.set(edge.relationship, index);
  });
  // A challenge of a challenge is drawn once what it challenges is.
  for (let changed = true; changed; ) {
    changed = false;
    edges.forEach((edge, index) => {
      if (drawn[index] || !edge.toRelationship) return;
      const target = first.get(edge.to);
      if (nodeShown.get(edge.from) === true && target !== undefined && drawn[target]) {
        drawn[index] = true;
        changed = true;
      }
    });
  }
  return drawn;
}

/**
 * The rows of `rows` whose nodes are shown, each nested under the nearest
 * row above it that is shown: the Argument Navigator of a subset. A shared
 * leaf's row (#996), written for its first copy, is shown for the first copy
 * shown, and names it.
 */
export function shownRows(rows: readonly Row[], shown: readonly boolean[], nodes: readonly DiagramNode[] = []): Row[] {
  if (shown.every(Boolean)) return [...rows];
  const out: Row[] = [];
  // The levels, as written, of the rows shown above this one that it is under.
  const above: number[] = [];
  for (const row of rows) {
    const node = row.node < nodes.length ? shownCopy(nodes, row.node, shown) : row.node;
    if (!shown[node]) continue;
    while (above.length > 0 && above[above.length - 1] >= row.level) above.pop();
    out.push({ ...row, node, level: above.length + 1 });
    above.push(row.level);
  }
  return out;
}
