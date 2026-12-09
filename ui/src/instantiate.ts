// Instantiate… (pattern templates plan, T10; TP17): offered in a case on a
// node drawn with pattern notation (the uninstantiated mark, a ball on the
// line into it, or a choice), or on a Goal whose branch holds such a node.
// The core decides which Goal the branch hangs from and refuses, with a code,
// what it cannot instantiate (AF-EDIT-123 to 125); this only says where the
// menu offers it.

import type { Diagram } from './core/Core';

/** Whether the node `id` of `diagram` is pattern notation itself. */
export function isPatternNotation(diagram: Diagram, id: string): boolean {
  const node = diagram.nodes.find((each) => each.id === id);
  if (!node) return false;
  return (
    node.kind === 'choice' ||
    node.decorators.some((decorator) => decorator.type === 'uninstantiated') ||
    diagram.edges.some((edge) => edge.to === id && !edge.toRelationship && edge.multiplicity !== null)
  );
}

/** Whether Instantiate… is offered on the node `id`: notation itself, or a Goal with notation below it. */
export function instantiateOffered(diagram: Diagram, id: string): boolean {
  if (isPatternNotation(diagram, id)) return true;
  const node = diagram.nodes.find((each) => each.id === id);
  if (!node || node.kind !== 'goal') return false;
  const seen = new Set<string>([id]);
  const stack = [id];
  while (stack.length > 0) {
    const at = stack.pop() as string;
    for (const edge of diagram.edges) {
      if (edge.from !== at || edge.toRelationship || seen.has(edge.to)) continue;
      if (isPatternNotation(diagram, edge.to)) return true;
      seen.add(edge.to);
      stack.push(edge.to);
    }
  }
  return false;
}
