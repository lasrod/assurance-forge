// Links to a node (DX21 of docs/roadmap/diagram-export.md):
// `#<element id>.<GSN identifier>`, `#case.G1` in a page of one diagram, else
// the SACM id where the node has no identifier or shares it. Readers cite
// identifiers, so a link names a node by its identifier first; the SACM id
// is the fallback, and a node whose SACM id is another's identifier has none.
// An away element shows the identifier of what it repeats: the identifier
// names the element itself, and the away element is named by its SACM id
// (X4, where every module's nodes are linked at once).

import type { DiagramNode } from './data';

/**
 * The node the identifier `identifier` names alone in `nodes`, or -1: the one
 * node that has it, or, where away elements repeat it (they show the
 * identifier of what they cite), the one node that has it and is not one.
 */
export function ownerOf(nodes: readonly DiagramNode[], identifier: string): number {
  if (identifier === '') return -1;
  const having = nodes.map((node, index) => ({ node, index })).filter(({ node }) => node.identifier.trim() === identifier);
  if (having.length === 1) return having[0].index;
  const own = having.filter(({ node }) => !node.away);
  return own.length === 1 ? own[0].index : -1;
}

/**
 * What names `nodes[index]` in a link: its identifier when it names it
 * alone ({@link ownerOf}), else its SACM id; null when that SACM id is
 * another node's identifier, which a link names first, so no link can name
 * it without naming the other.
 */
export function anchorOf(nodes: readonly DiagramNode[], index: number): string | null {
  const identifier = nodes[index].identifier.trim();
  if (ownerOf(nodes, identifier) === index) return identifier;
  const id = nodes[index].id;
  return nodes.some((node, each) => each !== index && node.identifier.trim() === id) ? null : id;
}

/** The fragment of a link to `nodes[index]` in the diagram mounted on the element `elementId`, null when none names it alone. */
export function fragmentOf(elementId: string, nodes: readonly DiagramNode[], index: number): string | null {
  if (!nodes[index]) return null;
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
  const owner = ownerOf(nodes, name);
  if (owner >= 0) return owner;
  const byId = nodes.findIndex((node) => node.id === name);
  return byId >= 0 ? byId : { missing: name };
}
