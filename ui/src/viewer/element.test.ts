// @vitest-environment happy-dom
// The website kit's element (X5 of docs/roadmap/diagram-export.md, DX12): what
// `show` draws and lists, how a page names a node, the faces it loads beside
// itself and nothing else, its attributes read, its definition guarded, two
// viewers on one page with ids of their own, and the module the kit carries.
// The element itself is tried in the browsers (e2e/website-kit.spec.ts).

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

import type { DiagramData, DiagramNode, Edge, Row, TreeElement } from './data';
import { AfDiagram, chosenTheme, define, fontsOf, isFontFile, outlinePlace, stacks, TAG } from './element';
import { copiesOf, nameOf, namesIn, nodeNamed, shownCopy, shownEdges, shownNodes, shownRows } from './subset';
import { mount, viewNamed, type Chosen, type Page } from './viewer';

const node = (id: string, identifier: string, more: Partial<DiagramNode> = {}): DiagramNode => ({
  id,
  element: `af-${id}`,
  kind: 'goal',
  identifier,
  undeveloped: false,
  uninstantiated: false,
  public: false,
  bounds: [0, 0, 100, 50],
  ...more,
});

describe('a node named by the page', () => {
  const nodes = [node('g1', 'G1'), node('s1', 'S1', { kind: 'strategy' }), node('away', 'G1', { away: { module: 'M' } }), node('n', ''), node('m1', 'G9', { module: 'Brakes' })];

  it('is read by its identifier, its identifier as shown, or its SACM id', () => {
    expect(nodeNamed(nodes, 'G1')).toBe(0);
    expect(nodeNamed(nodes, ' S1 ')).toBe(1);
    expect(nodeNamed(nodes, 'away')).toBe(2);
    expect(nodeNamed(nodes, 'n')).toBe(3);
    expect(nodeNamed(nodes, '[Brakes]G9')).toBe(4);
    expect(nodeNamed(nodes, 'G7')).toBe(-1);
    expect(nodeNamed(nodes, '')).toBe(-1);
  });

  it('is given back by its identifier where that names it alone, else its SACM id', () => {
    expect(nameOf(nodes, 0)).toBe('G1');
    expect(nameOf(nodes, 2)).toBe('away');
    expect(nameOf(nodes, 3)).toBe('n');
  });

  it('may be one of several, separated by spaces or commas', () => {
    expect(namesIn(' G1  S1,G2 ,, ')).toEqual(['G1', 'S1', 'G2']);
    expect(namesIn(null)).toEqual([]);
  });
});

describe('show (DX12)', () => {
  const nodes = [node('g1', 'G1'), node('s1', 'S1'), node('g2', 'G2'), node('c1', 'C1')];
  const edges: Edge[] = [
    { relationship: 'r1', from: 's1', to: 'g1' },
    { relationship: 'r2', from: 'g2', to: 's1' },
    { relationship: 'r3', from: 'c1', to: 'g1' },
    { relationship: 'r4', from: 'c1', to: 'r2', toRelationship: true },
  ];

  it('draws the nodes it names, every node without it', () => {
    expect(shownNodes(nodes, null)).toEqual([true, true, true, true]);
    expect(shownNodes(nodes, ['G1', 'S1', 'nothing'])).toEqual([true, true, false, false]);
    expect(shownNodes(nodes, [])).toEqual([false, false, false, false]);
  });

  it('draws a shared leaf it names under each node shown, and once alone (#996)', () => {
    const copies = [node('g1', 'G1'), node('sn', 'Sn1', { copyUnder: 'g1' }), node('g2', 'G2'), node('sn', 'Sn1', { copyUnder: 'g2' })];
    // Alone, the first copy; with its nodes, the copy under each.
    expect(shownNodes(copies, ['Sn1'])).toEqual([false, true, false, false]);
    expect(shownNodes(copies, ['G2', 'Sn1'])).toEqual([false, false, true, true]);
    expect(shownNodes(copies, ['G1', 'G2', 'Sn1'])).toEqual([true, true, true, true]);
    expect(shownNodes(copies, ['G2'])).toEqual([false, false, true, false]);
    // Named by its identifier, which names the one element: the first copy.
    expect(nodeNamed(copies, 'Sn1')).toBe(1);
    expect(nameOf(copies, 3)).toBe('Sn1');
    expect(copiesOf(copies, 3)).toEqual([1, 3]);
    expect(shownCopy(copies, 1, shownNodes(copies, ['G2', 'Sn1']))).toBe(3);
    // Each line ends at its own copy.
    const lines: Edge[] = [
      { relationship: 'e1', from: 'g1', to: 'sn' },
      { relationship: 'e2', from: 'g2', to: 'sn' },
    ];
    expect(shownEdges(lines, 2, copies, shownNodes(copies, ['G2', 'Sn1']))).toEqual([false, true]);
    expect(shownEdges(lines, 2, copies, shownNodes(copies, ['G1', 'G2', 'Sn1']))).toEqual([true, true]);
    // Its row, written for the first copy, names the copy shown.
    const rows: Row[] = [
      { node: 2, level: 1, reference: false },
      { node: 1, level: 2, reference: false },
    ];
    expect(shownRows(rows, shownNodes(copies, ['G2', 'Sn1']), copies)).toEqual([
      { node: 2, level: 1, reference: false },
      { node: 3, level: 2, reference: false },
    ]);
  });

  it('draws a line between two nodes shown, and a challenge of a line drawn', () => {
    expect(shownEdges(edges, 4, nodes, [true, true, false, false])).toEqual([true, false, false, false]);
    expect(shownEdges(edges, 4, nodes, [true, true, true, true])).toEqual([true, true, true, true]);
    // The challenger shown, what it challenges not.
    expect(shownEdges(edges, 4, nodes, [true, true, false, true])).toEqual([true, false, true, false]);
  });

  it('draws a challenge only when the line its arrow is on, its relationship’s first, is drawn', () => {
    // One relationship drawn as two lines, from S1 to G1 and to G2; the challenge's arrow is on the first.
    const split: Edge[] = [
      { relationship: 'r1', from: 's1', to: 'g1' },
      { relationship: 'r1', from: 's1', to: 'g2' },
      { relationship: 'r4', from: 'c1', to: 'r1', toRelationship: true },
    ];
    expect(shownEdges(split, 3, nodes, [false, true, true, true])).toEqual([false, true, false]);
    expect(shownEdges(split, 3, nodes, [true, true, false, true])).toEqual([true, false, true]);
  });

  it('draws every line where the data does not say their ends', () => {
    expect(shownEdges(undefined, 3, nodes, [true, false, false, false])).toEqual([true, true, true]);
    expect(shownEdges(edges, 5, nodes, [true, false, false, false])).toEqual([true, true, true, true, true]);
  });

  it('lists the nodes shown, each under the nearest node shown above it', () => {
    const rows: Row[] = [
      { node: 0, level: 1, reference: false },
      { node: 1, level: 2, reference: false },
      { node: 2, level: 3, reference: false },
      { node: 3, level: 2, reference: false },
    ];
    expect(shownRows(rows, [true, false, true, true])).toEqual([
      { node: 0, level: 1, reference: false },
      { node: 2, level: 2, reference: false },
      { node: 3, level: 2, reference: false },
    ]);
    expect(shownRows(rows, [false, false, true, true])).toEqual([
      { node: 2, level: 1, reference: false },
      { node: 3, level: 1, reference: false },
    ]);
    expect(shownRows(rows, [true, true, true, true])).toEqual(rows);
  });
});

describe('the faces (DX12, DX14)', () => {
  const base = 'https://docs.example/prefix/af/af-diagram-1.js';

  it('are loaded beside the viewer, never from a path or an address the data gives', () => {
    for (const file of ['case.sans.woff2', 'Brake #2.sans.woff2', 'ブレーキ.mono.woff2']) expect(isFontFile(file), file).toBe(true);
    for (const file of ['../case.sans.woff2', 'fonts/case.woff2', 'https://evil.example/x.woff2', 'a\\b.woff2', '.hidden.woff2', 'case.ttf', 7, null]) expect(isFontFile(file), String(file)).toBe(false);
    const fonts = fontsOf(
      {
        fonts: [
          { family: 'sans', weight: 400, file: 'Brake #2.sans.woff2' },
          { family: 'mono', weight: 400, file: 'https://evil.example/x.woff2' },
          { family: 'serif', weight: 400, file: 'case.serif.woff2' },
          { family: 'sansJp', weight: 700, file: 'case.jp.woff2' },
        ],
      },
      base,
    );
    expect(fonts.map((font) => font.url)).toEqual(['https://docs.example/prefix/af/Brake%20%232.sans.woff2']);
    expect(fontsOf({}, base)).toEqual([]);
  });

  it('are named for their data alone, in the stacks the drawing is set in', () => {
    expect(stacks({ sans: 'a-sans', sansJp: 'a-jp', mono: 'a-mono' })).toEqual({
      sans: "'a-sans','a-jp',system-ui,'Hiragino Sans','Yu Gothic UI','Noto Sans CJK JP','Noto Sans JP',sans-serif",
      mono: "'a-mono','a-sans','a-jp',ui-monospace,monospace",
    });
  });

  it('name the Japanese families before the generic one, whose face a browser picks by lang (#1190)', () => {
    const css = readFileSync(resolve(__dirname, 'viewer.css'), 'utf-8');
    const named = [...css.matchAll(/font-family:([^;]*\bsans-serif)\b/g)].map((match) => match[1].replace(/\)+$/, ''));
    expect(named).toHaveLength(2);
    for (const stack of [...named, stacks({ sans: 'a', sansJp: 'b', mono: 'c' }).sans]) {
      expect(stack.replace(/, /g, ',')).toMatch(/,'Hiragino Sans','Yu Gothic UI','Noto Sans CJK JP','Noto Sans JP',sans-serif$/);
    }
  });
});

describe('the attributes (DX12)', () => {
  it('outline is beside unless it says below or none', () => {
    expect([null, '', 'beside', 'BELOW', ' none ', 'left'].map(outlinePlace)).toEqual(['beside', 'beside', 'beside', 'below', 'none', 'beside']);
  });

  it("theme is light, dark, or the reader's", () => {
    expect([null, 'auto', 'light', 'dark', 'blue'].map(chosenTheme)).toEqual([null, null, 'light', 'dark', null]);
    // As the style reads it: a theme it would not match is the reader's.
    expect(['Dark', ' dark'].map(chosenTheme)).toEqual([null, null]);
  });

  it('view names a module by its identifier or SACM id, its argument view first', () => {
    const drawing: TreeElement = { name: 'svg', attributes: {}, children: [] };
    const views = [
      { title: 'Case', drawing, nodes: [], outline: [] },
      { title: 'Brakes architecture', module: { id: 'pkg', identifier: 'Brakes' }, architecture: true, drawing, nodes: [], outline: [] },
      { title: 'Brakes', module: { id: 'pkg', identifier: 'Brakes' }, drawing, nodes: [], outline: [] },
    ];
    expect(viewNamed(views, 'Brakes')).toBe(2);
    expect(viewNamed(views, 'pkg')).toBe(2);
    expect(viewNamed(views, 'Other')).toBe(-1);
    expect(viewNamed(views, null)).toBe(-1);
  });
});

describe('the element is defined once (DX12)', () => {
  it('by the module, and not again by a second copy or another major', () => {
    expect(customElements.get(TAG)).toBe(AfDiagram);
    expect(define()).toBe(false);
    expect(customElements.get(TAG)).toBe(AfDiagram);
    // A registry another major defined it in first keeps that one.
    class Other extends HTMLElement {}
    const registry = { defined: new Map<string, CustomElementConstructor>([[TAG, Other]]) };
    const fake = {
      get: (name: string) => registry.defined.get(name),
      define: (name: string, made: CustomElementConstructor) => registry.defined.set(name, made),
    } as unknown as CustomElementRegistry;
    expect(define(fake)).toBe(false);
    expect(registry.defined.get(TAG)).toBe(Other);
  });
});

/** A diagram of three nodes and two lines, drawn as the core draws one. */
function diagram(): DiagramData {
  const g = (id: string): TreeElement => ({ name: 'g', attributes: { id, class: 'af-node' }, children: [{ name: 'rect', attributes: { class: 'af-shape', x: '0', y: '0', width: '10', height: '10' }, children: [] }] });
  return {
    format: 'af-diagram',
    version: 1,
    generator: 'x',
    language: 'en',
    title: 'Case',
    drawing: {
      name: 'svg',
      attributes: { viewBox: '0 0 400 300', 'aria-labelledby': 'af-title' },
      children: [
        { name: 'title', attributes: { id: 'af-title' }, children: ['Case'] },
        { name: 'g', attributes: { class: 'af-edges' }, children: [{ name: 'g', attributes: { class: 'af-edge' }, children: [] }, { name: 'g', attributes: { class: 'af-edge' }, children: [] }] },
        { name: 'g', attributes: { class: 'af-nodes' }, children: [g('af-g1'), g('af-s1'), g('af-g2')] },
      ],
    },
    nodes: [node('g1', 'G1', { bounds: [10, 10, 100, 50] }), node('s1', 'S1', { kind: 'strategy', bounds: [10, 100, 100, 50] }), node('g2', 'G2', { bounds: [10, 200, 100, 50] })],
    outline: [
      { node: 0, level: 1, reference: false },
      { node: 1, level: 2, reference: false },
      { node: 2, level: 3, reference: false },
    ],
    edges: [
      { relationship: 'r1', from: 's1', to: 'g1' },
      { relationship: 'r2', from: 'g2', to: 's1' },
    ],
  };
}

/** A page for a viewer in `root`, light, nothing watched. */
function pageFor(root: Document | ShadowRoot): Page {
  return { window, document, root, theme: { isDark: () => false, toggle: () => {}, watch: () => () => {} } };
}

describe('two viewers on one page (DX12)', () => {
  it('share no id, and each draws what its page chose', () => {
    const one = document.createElement('div');
    const two = document.createElement('div');
    document.body.append(one, two);
    const chosen: Chosen[] = [];
    const first = mount(one, diagram(), pageFor(document), { elementId: null, prefix: 'af-diagram-1-', headings: false, wheelMoves: false });
    const second = mount(two, diagram(), pageFor(document), {
      elementId: null,
      prefix: 'af-diagram-2-',
      show: ['G1', 'S1'],
      highlight: ['S1', 'G2'],
      headings: false,
      onSelect: (each) => chosen.push(each),
    });
    const ids = [...document.querySelectorAll('[id]')].map((element) => element.id);
    expect(ids.length).toBeGreaterThan(8);
    expect(new Set(ids).size).toBe(ids.length);
    expect(ids.filter((id) => !id.startsWith('af-diagram-1-') && !id.startsWith('af-diagram-2-'))).toEqual([]);
    // Every reference to an id names one of its own viewer's.
    for (const host of [one, two]) {
      const own = new Set([...host.querySelectorAll('[id]')].map((element) => element.id));
      for (const element of host.querySelectorAll('[aria-labelledby],[aria-describedby],[aria-controls]')) {
        for (const name of ['aria-labelledby', 'aria-describedby', 'aria-controls']) {
          for (const id of (element.getAttribute(name) ?? '').split(/\s+/).filter(Boolean)) expect(own.has(id), `${name} ${id}`).toBe(true);
        }
      }
    }
    // The first draws every node and line; the second the two it shows, the line between them, and its row of each.
    const hidden = (host: HTMLElement, selector: string) => [...host.querySelectorAll(selector)].map((element) => element.classList.contains('afv-hide'));
    expect(hidden(one, '.af-nodes > g')).toEqual([false, false, false]);
    expect(hidden(two, '.af-nodes > g')).toEqual([false, false, true]);
    expect(hidden(two, '.af-edges > g')).toEqual([false, true]);
    expect([...two.querySelectorAll('[role=treeitem]')].map((row) => row.getAttribute('aria-level'))).toEqual(['1', '2']);
    // Only a node shown is marked; the titles are not headings, so the page's outline stays its own.
    expect(two.querySelectorAll('.afv-highlight')).toHaveLength(1);
    expect(one.querySelectorAll('.afv-highlight')).toHaveLength(0);
    expect(two.querySelectorAll('h1, h2, h3')).toHaveLength(0);
    // The parts a page styles.
    expect([...two.querySelectorAll('[part]')].map((element) => element.getAttribute('part'))).toEqual(['toolbar', 'diagram', 'details', 'outline']);
    // The reader's choice is told; the page's is not.
    second.update({ selected: 'G1' });
    expect(two.querySelector('[aria-selected=true]')?.getAttribute('data-node')).toBe('0');
    expect(chosen).toEqual([]);
    (two.querySelector('[role=treeitem][data-node="1"]') as HTMLElement).click();
    expect(chosen.map((each) => each.name)).toEqual(['S1']);
    // A node it does not show is not selected.
    second.update({ selected: 'G2' });
    expect(two.querySelector('[aria-selected=true]')?.getAttribute('data-node')).toBe('1');
    // A new subset draws again, the others' nodes where they were.
    second.update({ show: ['G1', 'S1', 'G2'] });
    expect(hidden(two, '.af-nodes > g')).toEqual([false, false, false]);
    expect(hidden(two, '.af-edges > g')).toEqual([false, false]);
    first.destroy();
    second.destroy();
    expect(one.childElementCount + two.childElementCount).toBe(0);
    one.remove();
    two.remove();
  });
});

describe('what the page changes leaves what the reader chose (#1773)', () => {
  const frame = () => new Promise<void>((done) => requestAnimationFrame(() => done()));
  const box = (host: HTMLElement) => host.querySelector('.afv-stage svg')?.getAttribute('viewBox');
  const selected = (host: HTMLElement) => host.querySelector('[aria-selected=true]')?.getAttribute('data-node') ?? null;
  const mounted = (data: DiagramData, options: Parameters<typeof mount>[3] = {}) => {
    const host = document.createElement('div');
    document.body.replaceChildren(host);
    return { host, viewer: mount(host, data, pageFor(document), { elementId: null, headings: false, ...options }) };
  };

  it('the view, the rows collapsed and the details closed stay as a new choice draws it again', async () => {
    const { host, viewer } = mounted(diagram());
    host.querySelector<HTMLElement>('[role=treeitem][data-node="2"]')!.click();
    await frame();
    // The reader collapses S1, over the node selected, pans away and closes the details.
    host.querySelector<HTMLElement>('[data-node="1"] .afv-row-toggle')!.click();
    host.querySelector<HTMLElement>('.afv-close')!.click();
    host.querySelector<HTMLElement>('.afv-stage')!.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight' }));
    const before = box(host);
    viewer.update({ highlight: ['G1'] });
    await frame();
    expect(box(host)).toBe(before);
    expect(selected(host)).toBe('2');
    expect(host.querySelector('[role=treeitem][data-node="1"]')?.getAttribute('aria-expanded')).toBe('false');
    expect(host.querySelector<HTMLElement>('.afv-details')!.hidden).toBe(true);
    // The keys are on a row that shows.
    expect(host.querySelector('[role=treeitem][tabindex="0"]')?.getAttribute('data-node')).toBe('1');
    viewer.destroy();
  });

  it('a node chosen as the page draws the view again still comes into view', async () => {
    const { host, viewer } = mounted(diagram(), { onSelect: () => viewer.update({ highlight: ['G1'] }) });
    const stage = host.querySelector<HTMLElement>('.afv-stage')!;
    for (let i = 0; i < 30; i += 1) stage.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown' }));
    const away = box(host);
    host.querySelector<HTMLElement>('[role=treeitem][data-node="1"]')!.click();
    await frame();
    expect(selected(host)).toBe('1');
    expect(box(host)).not.toBe(away);
    // The keys stay in the Navigator, on the row chosen.
    expect((document.activeElement as HTMLElement).dataset.node).toBe('1');
    viewer.destroy();
  });

  it('a node hidden by a subset and shown again has its details open, and its rows as they were', () => {
    const { host, viewer } = mounted(diagram());
    host.querySelector<HTMLElement>('[role=treeitem][data-node="1"]')!.click();
    host.querySelector<HTMLElement>('[data-node="1"] .afv-row-toggle')!.click();
    const navigator = host.querySelector<HTMLElement>('.afv-navigator')!;
    navigator.scrollTop = 40;
    viewer.update({ show: ['G1'] });
    expect(host.querySelector<HTMLElement>('.afv-details')!.hidden).toBe(true);
    viewer.update({ show: null });
    expect(selected(host)).toBe('1');
    expect(host.querySelector<HTMLElement>('.afv-details')!.hidden).toBe(false);
    expect(host.querySelector('[role=treeitem][data-node="1"]')?.getAttribute('aria-expanded')).toBe('false');
    expect(host.querySelector<HTMLElement>('.afv-navigator')!.scrollTop).toBe(40);
    viewer.destroy();
  });

  it('a drawing still fitted is fitted after it', async () => {
    const { host, viewer } = mounted(diagram());
    const before = box(host);
    viewer.update({ highlight: ['G1'] });
    await frame();
    expect(box(host)).toBe(before);
    viewer.destroy();
  });

  it('a node selected with the view is selected in the new view', () => {
    const module = (id: string, identifier: string) => ({ id, identifier, name: null });
    const { drawing, nodes, outline, edges } = diagram();
    const other = nodes.map((each) => ({ ...each, id: `m-${each.id}`, identifier: `M${each.identifier}` }));
    const data = { ...diagram(), modules: [{ module: module('m1', 'M1'), title: 'M1', drawing, nodes: other, outline, edges }] } as unknown as DiagramData;
    const { host, viewer } = mounted(data);
    viewer.update({ view: 'M1', selected: 'MS1' });
    expect(selected(host)).toBe('1');
    expect(host.querySelector('.afv-details')?.textContent).toContain('MS1');
    viewer.destroy();
  });

  it('keeps the page’s own state of its history as the address changes', () => {
    const { host, viewer } = mounted(diagram(), { elementId: 'case' });
    window.history.replaceState({ router: 7 }, '', window.location.pathname);
    host.querySelector<HTMLElement>('[role=treeitem][data-node="1"]')!.click();
    expect(window.location.hash).toBe('#case.S1');
    expect(window.history.state).toEqual({ router: 7 });
    viewer.destroy();
    window.history.replaceState(null, '', window.location.pathname);
  });

  it('a node’s move is dropped for a newer selection’s, and once the viewer is gone', () => {
    const waiting = new Map<number, FrameRequestCallback>();
    let count = 0;
    const own = Object.create(window, {
      requestAnimationFrame: { value: (then: FrameRequestCallback) => (waiting.set((count += 1), then), count) },
      cancelAnimationFrame: { value: (frame: number) => waiting.delete(frame) },
      history: { value: window.history },
      location: { value: window.location },
      addEventListener: { value: window.addEventListener.bind(window) },
      removeEventListener: { value: window.removeEventListener.bind(window) },
    }) as Window;
    const host = document.createElement('div');
    document.body.replaceChildren(host);
    const viewer = mount(host, diagram(), { ...pageFor(document), window: own }, { elementId: null });
    viewer.update({ selected: 'G1' });
    viewer.update({ selected: 'G2' });
    expect(waiting.size).toBe(1);
    viewer.destroy();
    expect(waiting.size).toBe(0);
  });

  it('a term pressed again closes its definition, and no title of the kit is a heading', () => {
    const data = diagram();
    data.nodes[0] = { ...data.nodes[0], statement: 'The speed is safe', terms: [{ term: 0, start: 4, end: 9, area: [12, 12, 20, 10] }] } as DiagramNode;
    const { host, viewer } = mounted({ ...data, glossary: [{ value: 'speed', definition: 'How fast' }] } as unknown as DiagramData);
    const press = () => {
      const target = host.querySelector('.afv-hit-term')!;
      for (const type of ['pointerdown', 'pointerup']) target.dispatchEvent(new PointerEvent(type, { bubbles: true, composed: true, button: 0, pointerId: 1, clientX: 5, clientY: 5 }));
    };
    const tip = host.querySelector<HTMLElement>('.afv-tip')!;
    press();
    expect(tip.hidden).toBe(false);
    expect(selected(host)).toBe('0');
    press();
    expect(tip.hidden).toBe(true);
    press();
    expect(tip.hidden).toBe(false);
    expect(host.querySelector('.afv-glossary-title')?.tagName).toBe('P');
    expect(host.querySelectorAll('h1, h2, h3')).toHaveLength(0);
    viewer.destroy();
  });

  it('an attribute changed leaves a node a link selected, and a node set before its view is selected in it', async () => {
    const { drawing, nodes, outline, edges } = diagram();
    const other = nodes.map((each) => ({ ...each, id: `m-${each.id}`, identifier: `M${each.identifier}` }));
    const data = { ...diagram(), modules: [{ module: { id: 'm1', identifier: 'M1', name: null }, title: 'M1', drawing, nodes: other, outline, edges }] };
    const fetched = globalThis.fetch;
    globalThis.fetch = ((address: URL | string) => Promise.resolve(new Response(String(address).endsWith('.css') ? '' : JSON.stringify(data)))) as typeof fetch;
    window.history.replaceState(null, '', `${window.location.pathname}#case.G2`);
    const element = document.createElement(TAG) as AfDiagram;
    try {
      element.setAttribute('src', 'case.diagram.json');
      document.body.replaceChildren(element);
      const host = element.shadowRoot!.firstElementChild as HTMLElement;
      await vi.waitFor(() => expect(selected(host)).toBe('2'));
      element.setAttribute('highlight', 'G1');
      await vi.waitFor(() => expect(host.querySelectorAll('.afv-highlight')).toHaveLength(1));
      expect(selected(host)).toBe('2');
      element.selected = 'MS1';
      element.setAttribute('view', 'M1');
      await vi.waitFor(() => expect(selected(host)).toBe('1'));
      expect(host.querySelector('.afv-details')?.textContent).toContain('MS1');
      // Asked for again after another view, though the attribute held it all along.
      element.removeAttribute('view');
      await vi.waitFor(() => expect(selected(host)).toBe(null));
      element.selected = 'MS1';
      element.setAttribute('view', 'M1');
      await vi.waitFor(() => expect(selected(host)).toBe('1'));
    } finally {
      element.remove();
      globalThis.fetch = fetched;
      window.history.replaceState(null, '', window.location.pathname);
    }
  });
});

/** A shared leaf, Sn1, drawn under G1 and under G2 (#996), as the core writes it: its rows name its first copy. */
function shared(): DiagramData {
  const g = (id: string): TreeElement => ({ name: 'g', attributes: { id, class: 'af-node' }, children: [] });
  return {
    ...diagram(),
    drawing: {
      name: 'svg',
      attributes: { viewBox: '0 0 400 300' },
      children: [
        { name: 'g', attributes: { class: 'af-edges' }, children: [{ name: 'g', attributes: { class: 'af-edge' }, children: [] }, { name: 'g', attributes: { class: 'af-edge' }, children: [] }] },
        { name: 'g', attributes: { class: 'af-nodes' }, children: [g('af-g1'), g('af-sn-1'), g('af-g2'), g('af-sn-2')] },
      ],
    },
    nodes: [
      node('g1', 'G1', { bounds: [10, 10, 100, 50] }),
      node('sn', 'Sn1', { kind: 'solution', copyUnder: 'g1', element: 'af-sn-1', bounds: [10, 100, 50, 50] }),
      node('g2', 'G2', { bounds: [200, 10, 100, 50] }),
      node('sn', 'Sn1', { kind: 'solution', copyUnder: 'g2', element: 'af-sn-2', bounds: [200, 100, 50, 50] }),
    ],
    outline: [
      { node: 0, level: 1, reference: false },
      { node: 1, level: 2, reference: false },
      { node: 2, level: 1, reference: false },
      { node: 1, level: 2, reference: true },
    ],
    edges: [
      { relationship: 'e1', from: 'g1', to: 'sn' },
      { relationship: 'e2', from: 'g2', to: 'sn' },
    ],
  };
}

describe('a shared leaf drawn under each node that uses it (#996)', () => {
  it('is highlighted at each copy, and a subset shows and selects the copy under the node it shows', () => {
    const whole = document.createElement('div');
    const part = document.createElement('div');
    document.body.append(whole, part);
    const options = { elementId: null, headings: false, wheelMoves: false, highlight: ['Sn1'] };
    const all = mount(whole, shared(), pageFor(document), { ...options, prefix: 'af-diagram-1-' });
    const some = mount(part, shared(), pageFor(document), { ...options, prefix: 'af-diagram-2-', show: ['G2', 'Sn1'] });
    expect(whole.querySelectorAll('.afv-highlight')).toHaveLength(2);
    const hidden = (host: HTMLElement, selector: string) => [...host.querySelectorAll(selector)].map((element) => element.classList.contains('afv-hide'));
    expect(hidden(part, '.af-nodes > g')).toEqual([true, true, false, false]);
    expect(hidden(part, '.af-edges > g')).toEqual([true, false]);
    expect(part.querySelectorAll('.afv-highlight')).toHaveLength(1);
    // Its rows name the copy shown: its own, nested under no node shown as an element with two parents is, and G2's reference.
    expect([...part.querySelectorAll('[role=treeitem]')].map((row) => row.getAttribute('data-node'))).toEqual(['3', '2', '3']);
    some.update({ selected: 'Sn1' });
    expect(part.querySelector('[aria-selected=true]')?.getAttribute('data-node')).toBe('3');
    all.destroy();
    some.destroy();
    whole.remove();
    part.remove();
  });
});

describe('the wheel (#1318)', () => {
  /** The viewer's view: its drawing's viewBox. */
  const box = (host: HTMLElement) => (host.querySelector('.afv-stage svg')?.getAttribute('viewBox') ?? '').split(' ').map(Number);
  /**
   * A wheel event on the viewer's drawing at its corner, `at` ms after the
   * last; its fields set on an event, for happy-dom's WheelEvent has no
   * pointer or keys.
   */
  let clock = 0;
  const turn = (host: HTMLElement, fields: Partial<Record<'deltaX' | 'deltaY' | 'deltaMode', number> & Record<'ctrlKey' | 'shiftKey', boolean>>, at = 1000) => {
    clock += at;
    const event = new Event('wheel', { bubbles: true, cancelable: true });
    const all = { deltaX: 0, deltaY: 0, deltaMode: 0, ctrlKey: false, metaKey: false, shiftKey: false, clientX: 0, clientY: 0, timeStamp: clock, ...fields };
    for (const [key, value] of Object.entries(all)) Object.defineProperty(event, key, { value });
    host.querySelector('.afv-stage')!.dispatchEvent(event);
    return event;
  };

  it('zooms by a mouse’s wheel and pans by a touchpad’s scroll, as the app’s canvas does; in the kit it leaves the wheel to the page', () => {
    const host = document.createElement('div');
    document.body.append(host);
    const viewer = mount(host, diagram(), pageFor(document), { elementId: null, prefix: 'wheel-' });
    // A mouse's notch zooms in: the box shows less.
    const before = box(host);
    expect(turn(host, { deltaY: -100 }).defaultPrevented).toBe(true);
    const zoomed = box(host);
    expect(zoomed[2]).toBeCloseTo(before[2] / Math.exp(0.5), 1);
    // A touchpad's small steps on both axes pan, at the same scale.
    turn(host, { deltaX: 3, deltaY: 4 });
    const panned = box(host);
    expect(panned[2]).toBeCloseTo(zoomed[2], 1);
    expect(panned[0]).toBeGreaterThan(zoomed[0]);
    expect(panned[1]).toBeGreaterThan(zoomed[1]);
    // Shift and a mouse's wheel pan sideways.
    turn(host, { deltaY: 100, shiftKey: true });
    const sideways = box(host);
    expect(sideways[2]).toBeCloseTo(panned[2], 1);
    expect(sideways[0]).toBeGreaterThan(panned[0]);
    expect(sideways[1]).toBe(panned[1]);
    // In the kit the wheel scrolls the page, and Ctrl with it still zooms.
    viewer.update({ wheelMoves: false });
    const kit = box(host);
    expect(turn(host, { deltaY: -100 }).defaultPrevented).toBe(false);
    expect(box(host)).toEqual(kit);
    expect(turn(host, { deltaY: -100, ctrlKey: true }).defaultPrevented).toBe(true);
    expect(box(host)[2]).toBeCloseTo(kit[2] / Math.exp(0.5), 1);
    viewer.destroy();
    host.remove();
  });
});

describe("the focus ring and a selected choice's ring (#1391)", () => {
  it('goes outside the ring while the choice is selected, and back round the node once it is not', () => {
    const data = diagram();
    const choice: TreeElement = {
      name: 'g',
      attributes: { id: 'af-c1', class: 'af-node' },
      children: [
        { name: 'polygon', attributes: { class: 'af-shape af-choice', points: '50,0 100,25 50,50 0,25' }, children: [] },
        { name: 'text', attributes: { class: 'af-meta af-mono', x: '104', y: '30' }, children: ['1 of 3'] },
      ],
    };
    const drawing = data.drawing.children[2] as TreeElement;
    drawing.children = [...drawing.children, choice];
    data.nodes = [...data.nodes, node('c1', 'C1', { kind: 'choice', bounds: [0, 0, 100, 50] })];
    data.outline = [...data.outline, { node: 3, level: 1, reference: false }];
    const host = document.createElement('div');
    document.body.append(host);
    const viewer = mount(host, data, pageFor(document), { elementId: null, prefix: 'af-diagram-9-', headings: false, wheelMoves: false });
    // The Navigator has the focus, on the choice's row.
    (host.querySelector('[role=treeitem][data-row="3"]') as HTMLElement).focus();
    const ring = host.querySelector('.afv-ring')!;
    const top = () => Number(ring.getAttribute('y'));
    expect(ring.classList.contains('afv-hide')).toBe(false);
    const plain = top();
    viewer.update({ selected: 'C1' });
    // Its outline and the second line outside it.
    expect(host.querySelectorAll('.afv-selection')).toHaveLength(2);
    // Further out than round the node alone: outside the choice's ring.
    expect(top()).toBeLessThan(plain - 1);
    viewer.update({ selected: null });
    expect(host.querySelectorAll('.afv-selection')).toHaveLength(0);
    expect(top()).toBeCloseTo(plain, 6);
    host.remove();
  });
});

describe("the line inside a selected node's outline, kept clear of what it holds (#1391)", () => {
  it("gives way to the heavy outline where an away element's compartment or a public Context's decorator comes near it", () => {
    const data = diagram();
    const nodesGroup = data.drawing.children[2] as TreeElement;
    // G1 away; G2 a public Context, its decorator in the rounded corner.
    data.nodes[0] = { ...data.nodes[0], away: { module: 'M' } };
    const context = nodesGroup.children[2] as TreeElement;
    context.children = [
      { name: 'rect', attributes: { class: 'af-shape', x: '10', y: '200', width: '100', height: '50', rx: '24', ry: '24' }, children: [] },
      { name: 'g', attributes: { class: 'af-public' }, children: [] },
    ];
    const away = nodesGroup.children[0] as TreeElement;
    away.children = [{ name: 'rect', attributes: { class: 'af-shape', x: '10', y: '10', width: '100', height: '50' }, children: [] }];
    // A stage of the drawing's own size: fitted at 89%, inside its margin.
    const own = ['clientWidth', 'clientHeight'].map((name) => [name, Object.getOwnPropertyDescriptor(HTMLElement.prototype, name)] as const);
    const sized = (name: string, value: number) => Object.defineProperty(HTMLElement.prototype, name, { configurable: true, get: () => value });
    sized('clientWidth', 400);
    sized('clientHeight', 300);
    const host = document.createElement('div');
    document.body.append(host);
    const viewer = mount(host, data, pageFor(document), { elementId: null, prefix: 'af-diagram-8-', headings: false, wheelMoves: false });
    const marks = () => ({ lines: host.querySelectorAll('.afv-selection').length, heavy: host.querySelectorAll('.afv-selection-heavy').length });
    expect(host.querySelector('.afv-zoom-level')?.textContent).toBe('Zoom 89%');
    // The public Context's corner keeps 3.43 units, 3.05px at 89%, short of the 3.5px the line and its ground take.
    viewer.update({ selected: 'G2' });
    expect(marks()).toEqual({ lines: 1, heavy: 1 });
    // The away goal's compartment keeps 4 units: 3.56px at 89%, room for the line inside; 2.85px at 71%, none.
    viewer.update({ selected: 'G1' });
    expect(marks()).toEqual({ lines: 2, heavy: 0 });
    (host.querySelector('.afv-zoom-out') as HTMLButtonElement).click();
    expect(marks()).toEqual({ lines: 1, heavy: 1 });
    host.remove();
    for (const [name, descriptor] of own) {
      if (descriptor) Object.defineProperty(HTMLElement.prototype, name, descriptor);
      else delete (HTMLElement.prototype as unknown as Record<string, unknown>)[name];
    }
  });
});
