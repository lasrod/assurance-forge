// The Argument Navigator: DATUM's tree of the argument, with the selected
// node's row brought into view when the selection is made elsewhere (#813).

import { useEffect, useMemo, useRef } from 'react';
import { Tree, type TreeNode } from '../design';
import { nodeOf } from './outline';

export interface ArgumentNavigatorProps {
  label: string;
  nodes: ReadonlyArray<TreeNode<string>>;
  /** The selected node, whose own row is the selected one. */
  selected: string | null;
  /**
   * A row chosen, by the node it is of: a reference row's is the node it
   * refers to; and by its tree value, which the canvas's row keys are.
   */
  onSelect: (node: string, row: string) => void;
  expanded: ReadonlySet<string>;
  onExpandedChange: (expanded: Set<string>) => void;
  /**
   * A context menu is open or asked for: DATUM's closes at any scroll on the
   * page, so the row waits until it has closed.
   */
  hold?: boolean;
}

/** Every row's value, under closed branches too. */
function valuesOf(nodes: ReadonlyArray<TreeNode<string>>): Set<string> {
  const values = new Set<string>();
  const walk = (list: ReadonlyArray<TreeNode<string>>) =>
    list.forEach((node) => {
      values.add(node.value);
      if (node.children) walk(node.children);
    });
  walk(nodes);
  return values;
}

/**
 * The tree, which brings the selected node's row into view, no further than
 * it must be, when the selection changes to a node and when the tree is first
 * shown with one: from the canvas, a Problems row, a module opened with an
 * element selected. A row chosen in the tree is where it was chosen and is
 * left there. A row not drawn yet, as one under a branch opened for it after
 * this render, is brought in once it is drawn, and while a context menu is
 * open, once it has closed.
 */
export function ArgumentNavigator({ label, nodes, selected, onSelect, expanded, onExpandedChange, hold = false }: ArgumentNavigatorProps) {
  const box = useRef<HTMLDivElement>(null);
  const values = useMemo(() => valuesOf(nodes), [nodes]);
  // The node a row chosen here is to select, until it or another node is
  // selected, or the focus leaves the tree. A module shown for it clears the
  // selection first: the choice holds through that.
  const chosen = useRef<string | null>(null);
  // The node whose row is to be brought into view once it is drawn.
  const wanted = useRef<string | null>(null);
  useEffect(() => {
    if (selected === null) {
      wanted.current = null;
      return;
    }
    wanted.current = selected === chosen.current ? null : selected;
    chosen.current = null;
  }, [selected]);
  // After each render, but only while a row is wanted: once in view, it is
  // not asked for again until the selection changes. The tree is searched
  // only for a node it has: a line has no row, and a node just added may
  // have none until the outline that lists it comes.
  useEffect(() => {
    const id = wanted.current;
    if (id === null || hold || !values.has(id)) return;
    const row = box.current?.querySelector(`[role="treeitem"][data-value="${CSS.escape(id)}"]`);
    if (!row || row.getClientRects().length === 0) return;
    wanted.current = null;
    row.scrollIntoView({ block: 'nearest' });
  });
  const choose = (value: string) => {
    const node = nodeOf(value);
    // The node selected already: no selection comes for the choice to hold.
    chosen.current = node === selected ? null : node;
    onSelect(node, value);
  };
  return (
    <div
      ref={box}
      className="af-navigator"
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget as Node | null)) chosen.current = null;
      }}
    >
      <Tree label={label} nodes={nodes} selected={selected} onSelect={choose} expanded={expanded} onExpandedChange={onExpandedChange} />
    </div>
  );
}
