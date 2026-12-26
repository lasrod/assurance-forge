// @vitest-environment happy-dom
//
// The Argument Navigator brings the selected row into view when the
// selection is made elsewhere, and only then (#813). The browser checks, of
// the scroll box itself, are in e2e/navigator-scroll.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ArgumentNavigator } from './ArgumentNavigator';
import { nest } from './outline';
import type { TreeNode } from '../design';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const NODES: TreeNode<string>[] = [
  {
    value: 'G1',
    label: 'G1',
    children: [
      { value: 'S1', label: 'S1', children: [{ value: 'G2', label: 'G2' }, { value: 'G3', label: 'G3' }] },
      { value: ' S1 G2', label: 'G2 again' },
    ],
  },
];

let host: HTMLElement;
let root: Root;
let scrolled: { value: string | undefined; options: unknown }[];
let picked: string[];

function show(selected: string | null, expanded: ReadonlySet<string>, nodes = NODES, hold = false) {
  act(() =>
    root.render(
      <ArgumentNavigator
        label="Argument Navigator"
        nodes={nodes}
        selected={selected}
        onSelect={(node) => picked.push(node)}
        expanded={expanded}
        onExpandedChange={() => undefined}
        hold={hold}
      />,
    ),
  );
}

const row = (value: string) => host.querySelector<HTMLElement>(`[role="treeitem"][data-value="${CSS.escape(value)}"]`)!;
const ALL = new Set(['G1', 'S1']);

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  scrolled = [];
  picked = [];
  vi.spyOn(Element.prototype, 'scrollIntoView').mockImplementation(function (this: Element, options?: boolean | ScrollIntoViewOptions) {
    scrolled.push({ value: (this as HTMLElement).dataset.value, options });
  });
  // A row drawn is shown: happy-dom lays nothing out.
  vi.spyOn(Element.prototype, 'getClientRects').mockImplementation(() => [new DOMRect(0, 0, 10, 10)] as unknown as DOMRectList);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  vi.restoreAllMocks();
});

describe('the Argument Navigator', () => {
  it('shows a chain of 20,000 goals under each other, which left the page blank (#1681)', () => {
    const rows = Array.from({ length: 20_000 }, (_, at) => ({ id: `G${at + 1}`, level: at + 1 }));
    const { nodes, branches } = nest(rows, (each) => ({ label: each.id }));
    show('G1', new Set(branches), nodes);
    expect(row('G1')).not.toBeNull();
  });

  it('brings the selected row into view when first shown with a selection, no further than it must be', () => {
    show('G3', ALL);
    expect(scrolled).toEqual([{ value: 'G3', options: { block: 'nearest' } }]);
  });

  it('brings the row in once for each selection made elsewhere, and not on a render that keeps it', () => {
    show(null, ALL);
    expect(scrolled).toEqual([]);
    show('G2', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G2']);
    // A new revision's nodes, the same selection: left where it is.
    show('G2', ALL, structuredClone(NODES));
    show('G2', new Set(ALL));
    expect(scrolled.map((each) => each.value)).toEqual(['G2']);
    show('G3', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G2', 'G3']);
  });

  it('leaves a row chosen in the tree where it was chosen, a reference row too', () => {
    show('G1', ALL);
    scrolled = [];
    act(() => row('G3').click());
    expect(picked).toEqual(['G3']);
    show('G3', ALL);
    act(() => row(' S1 G2').click());
    expect(picked).toEqual(['G3', 'G2']);
    show('G2', ALL);
    expect(scrolled).toEqual([]);
    // The next selection made elsewhere is brought in again.
    show('G1', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G1']);
  });

  it('holds a choice in the tree through the selection cleared while its module is shown', () => {
    show('G1', ALL);
    scrolled = [];
    act(() => row('G3').click());
    show(null, ALL);
    show('G3', ALL);
    expect(scrolled).toEqual([]);
  });

  it('lets a choice go that no selection follows: the row already selected, or the focus gone from the tree', () => {
    show('G3', ALL);
    scrolled = [];
    act(() => row('G3').click());
    show(null, ALL);
    show('G3', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G3']);
    // A module that failed to open for a row: the user goes elsewhere.
    act(() => row('G2').click());
    const outside = document.createElement('button');
    document.body.append(outside);
    act(() => row('G2').dispatchEvent(new FocusEvent('focusout', { bubbles: true, relatedTarget: outside })));
    outside.remove();
    show(null, ALL);
    show('G2', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G3', 'G2']);
  });

  it('holds the row while a context menu is open, and brings it in once the menu closes', () => {
    show('G1', ALL);
    scrolled = [];
    show('G3', ALL, NODES, true);
    show('G3', new Set(ALL), NODES, true);
    expect(scrolled).toEqual([]);
    show('G3', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G3']);
  });

  it('brings in a node selected before the outline that lists it comes, once it does', () => {
    show('G1', ALL);
    scrolled = [];
    show('G4', ALL);
    show('G4', ALL, structuredClone(NODES));
    expect(scrolled).toEqual([]);
    const grown = structuredClone(NODES);
    grown[0].children = [...grown[0].children!, { value: 'G4', label: 'G4' }];
    show('G4', ALL, grown);
    expect(scrolled.map((each) => each.value)).toEqual(['G4']);
  });

  it('brings in a row under a closed branch once the branch is opened for it', () => {
    show('G1', new Set(['G1']));
    scrolled = [];
    show('G3', new Set(['G1']));
    expect(row('G3')).toBeNull();
    expect(scrolled).toEqual([]);
    show('G3', ALL);
    expect(scrolled.map((each) => each.value)).toEqual(['G3']);
    show('G3', new Set(ALL));
    expect(scrolled.map((each) => each.value)).toEqual(['G3']);
  });
});
