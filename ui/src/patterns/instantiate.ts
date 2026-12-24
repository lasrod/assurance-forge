// Instantiate… (pattern templates plan, T10; TP17): offered in a case on a
// node drawn with pattern notation (the uninstantiated mark, a ball on the
// line into it, or a choice), or on a Goal whose branch holds such a node.
// The core decides which Goal the branch hangs from and refuses, with a code,
// what it cannot instantiate (AF-EDIT-123 to 125); this only says where the
// menu offers it.

import type { Diagram } from '../core/Core';

/** The refusal the dialog shows when the core could not read the branch at all. */
export const INSTANTIATE_UNREAD = 'instantiate-unread';

/** The nodes of `diagram` that are pattern notation themselves, found in one pass. */
function notationOf(diagram: Diagram): Set<string> {
  const notation = new Set<string>();
  for (const node of diagram.nodes) {
    if (node.kind === 'choice' || node.decorators.some((decorator) => decorator.type === 'uninstantiated')) notation.add(node.id);
  }
  for (const edge of diagram.edges) {
    if (!edge.toRelationship && edge.multiplicity !== null) notation.add(edge.to);
  }
  return notation;
}

/** Whether the node `id` of `diagram` is pattern notation itself. */
export function isPatternNotation(diagram: Diagram, id: string): boolean {
  return notationOf(diagram).has(id);
}

/**
 * Whether Instantiate… is offered on the node `id`: notation itself, or a
 * Goal with notation below it, or in the confidence argument of an assurance
 * claim point on a line below it, which goes with the line. Linear in the diagram: the menu asks it as it
 * is drawn, on cases of thousands of nodes.
 */
export function instantiateOffered(diagram: Diagram, id: string): boolean {
  const notation = notationOf(diagram);
  if (notation.has(id)) return true;
  const node = diagram.nodes.find((each) => each.id === id);
  if (!node || node.kind !== 'goal') return false;
  const children = new Map<string, string[]>();
  for (const edge of diagram.edges) {
    if (edge.toRelationship) continue;
    const lower = [edge.to, ...edge.acps.map((acp) => acp.claim)];
    const below = children.get(edge.from);
    if (below) below.push(...lower);
    else children.set(edge.from, lower);
  }
  const seen = new Set<string>([id]);
  const stack = [id];
  while (stack.length > 0) {
    for (const child of children.get(stack.pop() as string) ?? []) {
      if (seen.has(child)) continue;
      if (notation.has(child)) return true;
      seen.add(child);
      stack.push(child);
    }
  }
  return false;
}
