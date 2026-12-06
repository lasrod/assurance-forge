// Links to a node (DX21 of docs/roadmap/diagram-export.md):
// `#<element id>.<GSN identifier>`, `#case.G1` in a page of one diagram, else
// the SACM id where the node has no identifier or shares it. Readers cite
// identifiers, so a link names a node by its identifier first; the SACM id
// is the fallback, and a node whose SACM id is another's identifier has none.

import type { DiagramNode } from './data';

/**
 * What names `nodes[index]` in a link: its identifier when no other node has
 * it, else its SACM id; null when that SACM id is another node's identifier,
 * which a link names first, so no link can name it without naming the other.
 */
export function anchorOf(nodes: readonly DiagramNode[], index: number): string | null {
  const identifier = nodes[index].identifier.trim();
  if (identifier !== '' && nodes.filter((node) => node.identifier.trim() === identifier).length === 1) return identifier;
  const id = nodes[index].id;
  return nodes.some((node, each) => each !== index && node.identifier.trim() === id) ? null : id;
}

/** The fragment of a link to `nodes[index]` in the diagram mounted on the element `elementId`, null when none names it alone. */
export function fragmentOf(elementId: string, nodes: readonly DiagramNode[], index: number): string | null {
  const anchor = anchorOf(nodes, index);
  return anchor === null ? null : `#${elementId}.${encodeURIComponent(anchor)}`;
}

/**
 * What the fragment `hash` names in the diagram on `elementId`: `null` when
 * it is not a link into it, `{ missing }` when it names no node of it, else
 * the node's index. An identifier is read first, then a SACM id.
 */
export function nodeOfFragment(hash: string, elementId: string, nodes: readonly DiagramNode[]): number | { missing: string } | null {
  const fragment = hash.startsWith('#') ? hash.slice(1) : hash;
  const prefix = `${elementId}.`;
  if (!fragment.startsWith(prefix)) return null;
  let name: string;
  try {
    name = decodeURIComponent(fragment.slice(prefix.length));
  } catch {
    return { missing: fragment.slice(prefix.length) };
  }
  const byIdentifier = nodes.map((node, index) => ({ node, index })).filter(({ node }) => node.identifier.trim() === name);
  if (byIdentifier.length === 1) return byIdentifier[0].index;
  const byId = nodes.findIndex((node) => node.id === name);
  return byId >= 0 ? byId : { missing: name };
}
