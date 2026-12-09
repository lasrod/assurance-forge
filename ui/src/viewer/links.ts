// Links to a node (DX21 of docs/roadmap/diagram-export.md):
// `#<element id>.<GSN identifier>`, `#case.G1` in a page of one diagram, else
// the SACM id where the node has no identifier or shares it. Readers cite
// identifiers, so a link names a node by its identifier first; the SACM id
// is the fallback, and a node whose SACM id is another's identifier has none.
// An away element shows the identifier of what it repeats: the identifier
// names the element itself, and the away element is named by its SACM id.
// With every module a view (X4), an identifier is read over every view's
// nodes, and where views share it, in the view shown.

import { distinctNodes, type DiagramNode, type DiagramView } from './data';

/**
 * The node the identifier `identifier` names alone in `nodes`, or -1: the one
 * node that has it, or, where away elements repeat it (they show the
 * identifier of what they cite), the one node that has it and is not one.
 * A shared leaf's copies (#996) are one node, named by the first.
 */
export function ownerOf(nodes: readonly DiagramNode[], identifier: string): number {
  if (identifier === '') return -1;
  // A shared leaf's copies (#996) are one node: its first.
  const having = nodes
    .map((node, index) => ({ node, index }))
    .filter(({ node, index }) => node.identifier.trim() === identifier && nodes.findIndex((each) => each.id === node.id) === index);
  if (having.length === 1) return having[0].index;
  const own = having.filter(({ node }) => !node.away);
  return own.length === 1 ? own[0].index : -1;
}

/** The links of a page of several views (X4): what a fragment names, and the fragment that names a node. */
export interface Links {
  /** The SACM id of the node `hash` names: `null` when it is not a link into the page, `{ missing }` when it names none. */
  read(hash: string): string | { missing: string } | null;
  /** The fragment that names the node of SACM id `id`, null when none names it alone. */
  write(id: string): string | null;
}

/**
 * The links of the views `views` on the element `elementId` (DX21, X4): an
 * identifier names the one node of every view's nodes, each once, that has
 * it, an element before an away element that repeats it; where views share
 * it, the one of the page's own view, as a page of one view reads it, so
 * `#case.G1` names the G1 of the module shown even when other modules have a
 * G1 of their own. A node is named by its identifier where that reads back
 * to it, else by its SACM id where that does.
 */
export function linksOf(elementId: string, views: readonly DiagramView[]): Links {
  const own = views[0]?.nodes ?? [];
  const all = views.length > 1 ? distinctNodes(views) : own;
  const read = (hash: string): string | { missing: string } | null => {
    const fragment = hash.startsWith('#') ? hash.slice(1) : hash;
    const prefix = `${elementId}.`;
    if (!fragment.startsWith(prefix)) return null;
    let name: string;
    try {
      name = decodeURIComponent(fragment.slice(prefix.length));
    } catch {
      return { missing: fragment.slice(prefix.length) };
    }
    // The identifier over every view, where an element is read before an away element that repeats
    // its identifier; where views share it, in the view shown; then a SACM id.
    const anywhere = ownerOf(all, name);
    if (anywhere >= 0) return all[anywhere].id;
    const here = ownerOf(own, name);
    if (here >= 0) return own[here].id;
    return all.find((node) => node.id === name)?.id ?? { missing: name };
  };
  const write = (id: string): string | null => {
    const node = all.find((each) => each.id === id);
    if (!node) return null;
    for (const anchor of [node.identifier.trim(), id]) {
      if (anchor === '') continue;
      const fragment = `#${elementId}.${encodeURIComponent(anchor)}`;
      if (read(fragment) === id) return fragment;
    }
    return null;
  };
  return { read, write };
}

