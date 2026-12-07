// The Argument Navigator: DATUM's tree of the argument, with the selected
// node's row brought into view when the selection is made elsewhere (#813).

import { useEffect, useRef } from 'react';
import { Tree, type TreeNode } from './design';
import { nodeOf } from './outline';

export interface ArgumentNavigatorProps {
  label: string;
  nodes: ReadonlyArray<TreeNode<string>>;
  /** The selected node, whose own row is the selected one. */
  selected: string | null;
  /** A row chosen, by the node it is of: a reference row's is the node it refers to. */
  onSelect: (node: string) => void;
  expanded: ReadonlySet<string>;
  onExpandedChange: (expanded: Set<string>) => void;
}

/**
 * The tree, which brings the selected node's row into view, no further than
 * it must be, when the selection changes and when the tree is first shown
 * with one: from the canvas, a Problems row, a module opened with an element
 * selected. A row chosen in the tree is where it was chosen and is left
 * there. A row not drawn yet, as one under a branch opened for it after this
 * render, is brought in once it is drawn.
 */
export function ArgumentNavigator({ label, nodes, selected, onSelect, expanded, onExpandedChange }: ArgumentNavigatorProps) {
  const box = useRef<HTMLDivElement>(null);
  // The node a row chosen here selects, until the selection changes.
  const chosen = useRef<string | null>(null);
  // The node whose row is to be brought into view once it is drawn.
  const wanted = useRef<string | null>(null);
  useEffect(() => {
    wanted.current = selected !== null && selected !== chosen.current ? selected : null;
    chosen.current = null;
  }, [selected]);
  // After each render, but only while a row is wanted: once in view, it is
  // not asked for again until the selection changes.
  useEffect(() => {
    const id = wanted.current;
    if (id === null) return;
    const row = box.current?.querySelector(`[role="treeitem"][data-value="${CSS.escape(id)}"]`);
    if (!row || row.getClientRects().length === 0) return;
    wanted.current = null;
    row.scrollIntoView({ block: 'nearest' });
  });
  const choose = (value: string) => {
    const node = nodeOf(value);
    chosen.current = node;
    onSelect(node);
  };
  return (
    <div ref={box} className="af-navigator">
      <Tree label={label} nodes={nodes} selected={selected} onSelect={choose} expanded={expanded} onExpandedChange={onExpandedChange} />
    </div>
  );
}
