// The interactive page's viewer (X3 of docs/roadmap/diagram-export.md): what
// it reads, how links name a node (DX21), the keyboard tree (DX13), pan and
// zoom, what it builds of the drawing, its words (DX23), and that it holds
// nothing of DATUM (DX20). The page itself is tried in the browsers
// (e2e/interactive-export.spec.ts).

import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

import { builds, buildsElement } from './build';
import { distinctNodes, glossaryOf, isUnread, readData, statementParts, termLabel, viewsOf, type DiagramData, type DiagramNode, type Row } from './data';
import { anchorOf, fragmentOf, nodeOfFragment } from './links';
import { hiddenNodes, placeOf, reachable, step, unfoldTo } from './tree';
import { fit, panBy, reveal, shows, viewBox, zoomAt, ZOOM_STEP } from './view';
import { viewHolding } from './viewer';
import { kindWords, nodeLabel, wordsFor } from './words';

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

describe('the data', () => {
  const data = { format: 'af-diagram', version: 1, generator: 'x', language: 'en', title: 't', drawing: { name: 'svg', attributes: {}, children: [] }, nodes: [], outline: [] };

  it('is read in its own format and major, with fields it does not know ignored', () => {
    const read = readData(JSON.stringify({ ...data, later: { minor: true } }));
    expect(isUnread(read)).toBe(false);
  });

  it('of another format or major is refused, saying which', () => {
    expect(readData('{')).toEqual({ refused: 'format' });
    expect(readData(JSON.stringify({ ...data, format: 'other' }))).toEqual({ refused: 'format' });
    expect(readData(JSON.stringify({ ...data, version: 2 }))).toEqual({ refused: 'version', version: 2 });
    expect(readData(JSON.stringify({ ...data, nodes: null }))).toEqual({ refused: 'format' });
  });

  it('reads back the escapes the core writes (DX14)', () => {
    const read = readData('{"format":"af-diagram","version":1,"generator":"x","language":"en","title":"\\u003c/script\\u003e \\u0026 \\u2028","drawing":{"name":"svg","attributes":{},"children":[]},"nodes":[],"outline":[]}');
    expect(isUnread(read) ? null : read.title).toBe('</script> & \u2028');
  });
});

describe('what readers can see (X4)', () => {
  const drawing = { name: 'svg', attributes: {}, children: [] };
  const data: DiagramData = {
    format: 'af-diagram',
    version: 1,
    generator: 'x',
    language: 'en',
    title: 'Whole case',
    drawing,
    nodes: [node('g1', 'G1'), node('away', 'BG1', { away: { module: 'Braking' }, opens: { package: 'pkg_b', select: 'bg1', areas: [[0, 40, 100, 10]] } })],
    outline: [{ node: 0, level: 1, reference: false }],
    glossary: [{ id: 't1', kind: 'term', name: 'Hazard', value: 'hazard', definition: 'A source of harm.' }, { id: 't2', kind: 'expression', value: 'ISO 26262' }],
    modules: [
      { title: 'Braking', module: { id: 'pkg_b', identifier: 'Braking' }, drawing, nodes: [node('bg1', 'BG1'), node('g1', 'G1')], outline: [] },
      { title: 'Broken', drawing: null, nodes: [], outline: [] } as unknown as NonNullable<DiagramData['modules']>[number],
    ],
  };

  it('are the views of the modules after the diagram’s own, leaving out one it cannot show', () => {
    const views = viewsOf(data);
    expect(views.map((view) => view.title)).toEqual(['Whole case', 'Braking']);
    expect(views[1].module?.id).toBe('pkg_b');
    expect(viewsOf({ ...data, modules: 'no' as unknown as [] }).length).toBe(1);
  });

  it('link each node once, the first view’s first, so a link names the same node in every view (DX21)', () => {
    const linked = distinctNodes(viewsOf(data));
    expect(linked.map((each) => each.id)).toEqual(['g1', 'away', 'bg1']);
    // The away element repeats BG1's identifier: the identifier names BG1, the away element its SACM id.
    expect(fragmentOf('case', linked, 0)).toBe('#case.G1');
    expect(fragmentOf('case', linked, 1)).toBe('#case.away');
    expect(fragmentOf('case', linked, 2)).toBe('#case.BG1');
    expect(nodeOfFragment('#case.BG1', 'case', linked)).toBe(2);
    expect(nodeOfFragment('#case.away', 'case', linked)).toBe(1);
    // Two elements of one identifier, each repeated, are named by their SACM ids.
    const twice = [node('a', 'G9'), node('b', 'G9'), node('c', 'G9', { away: { module: 'M' } })];
    expect([0, 1, 2].map((index) => fragmentOf('case', twice, index))).toEqual(['#case.a', '#case.b', '#case.c']);
  });

  it('open a link to a node the view shown lacks in its own module’s view, not where it is another package’s', () => {
    const views = viewsOf(data);
    const other = { title: 'Other', module: { id: 'pkg_o', identifier: 'Other' }, drawing, outline: [], nodes: [node('bg1', 'BG1', { opens: { package: 'pkg_b', select: 'bg1', areas: [] } })] };
    const withOther = [views[0], other, views[1]];
    expect(viewHolding(withOther, 'bg1')).toBe(2);
    expect(viewHolding(withOther, 'g1')).toBe(2);
    expect(viewHolding([views[0]], 'g1')).toBe(0);
    expect(viewHolding(withOther, 'nowhere')).toBe(-1);
  });

  it('are the glossary’s terms by name, or by text without one', () => {
    const terms = glossaryOf(data);
    expect(terms.map(termLabel)).toEqual(['Hazard', 'ISO 26262']);
    expect(glossaryOf({ ...data, glossary: undefined })).toEqual([]);
    expect(glossaryOf({ ...data, glossary: [{ id: 'x' }] as unknown as [] })).toEqual([]);
  });

  it('cut a description at its terms, in UTF-16 units, leaving out a use with no place or overlapping one', () => {
    const statement = 'Each hazard of the ODD — 危険源 — is controlled.';
    const at = (text: string) => statement.indexOf(text);
    const parts = statementParts(statement, [
      { term: 1, area: [0, 0, 1, 1], start: at('ODD'), end: at('ODD') + 3 },
      { term: 0, area: [0, 0, 1, 1], start: at('hazard'), end: at('hazard') + 6 },
      { term: 2, area: [0, 0, 1, 1], start: at('危険源'), end: at('危険源') + 3 },
      { term: 3, area: [0, 0, 1, 1], start: at('ODD') + 1, end: at('ODD') + 2 },
      { term: 4, area: [0, 0, 1, 1] },
      { term: 5, area: [0, 0, 1, 1], start: 0, end: 999 },
    ]);
    expect(parts.map((part) => (typeof part === 'string' ? part : `[${part.text}]`)).join('')).toBe('Each [hazard] of the [ODD] — [危険源] — is controlled.');
    expect(statementParts('plain')).toEqual(['plain']);
  });

  it('have their words in both languages', () => {
    for (const language of ['en', 'ja']) {
      const words = wordsFor(language);
      for (const key of ['glossary', 'view', 'openModule', 'sacmClass', 'declaration', 'sacmId', 'noDefinition'] as const) expect(words[key], `${language} ${key}`).toBeTruthy();
    }
    expect(wordsFor('ja').glossary).toBe('用語集');
  });
});

describe('links to a node (DX21)', () => {
  const nodes = [node('n1', 'G1'), node('n2', 'G2'), node('n3', 'G2'), node('n4', ''), node('n.5', 'ゴール 5')];

  it('name a node by its identifier, or by its SACM id where it has none or shares it', () => {
    expect(anchorOf(nodes, 0)).toBe('G1');
    expect(anchorOf(nodes, 1)).toBe('n2');
    expect(anchorOf(nodes, 3)).toBe('n4');
    expect(fragmentOf('case', nodes, 0)).toBe('#case.G1');
    expect(fragmentOf('case', nodes, 4)).toBe(`#case.${encodeURIComponent('ゴール 5')}`);
  });

  it('are read back to the node they name, by identifier first', () => {
    for (let index = 0; index < nodes.length; index++) {
      expect(nodeOfFragment(fragmentOf('case', nodes, index) ?? '', 'case', nodes)).toBe(index);
    }
    expect(nodeOfFragment('#case.n1', 'case', nodes)).toBe(0);
    expect(nodeOfFragment('#case.G9', 'case', nodes)).toEqual({ missing: 'G9' });
    expect(nodeOfFragment('#case.%E0%A4', 'case', nodes)).toEqual({ missing: '%E0%A4' });
    expect(nodeOfFragment('#other.G1', 'case', nodes)).toBeNull();
    expect(nodeOfFragment('', 'case', nodes)).toBeNull();
  });

  it('never name another node: a SACM id that is another node’s identifier names none', () => {
    // A shares G1 with B, so falls back to its SACM id, G2, which is C's identifier.
    const clash = [node('G2', 'G1'), node('b', 'G1'), node('c', 'G2')];
    expect(anchorOf(clash, 0)).toBeNull();
    expect(fragmentOf('case', clash, 0)).toBeNull();
    expect(nodeOfFragment('#case.G2', 'case', clash)).toBe(2);
    expect(anchorOf(clash, 1)).toBe('b');
    for (const index of [1, 2]) expect(nodeOfFragment(fragmentOf('case', clash, index) ?? '', 'case', clash)).toBe(index);
  });
});

describe('the keyboard tree (DX13)', () => {
  // G1 > (S1 > (G2, G3), C1); G3 again under C1's sibling as a reference.
  const rows: Row[] = [
    { node: 0, level: 1, reference: false },
    { node: 1, level: 2, reference: false },
    { node: 2, level: 3, reference: false },
    { node: 3, level: 3, reference: false },
    { node: 4, level: 2, reference: false },
    { node: 3, level: 3, reference: true },
  ];
  const none = new Set<number>();

  it('moves down, up, home and end through the rows reached', () => {
    expect(step(rows, none, 0, 'ArrowDown').at).toBe(1);
    expect(step(rows, none, 5, 'ArrowDown').at).toBe(5);
    expect(step(rows, none, 2, 'ArrowUp').at).toBe(1);
    expect(step(rows, none, 0, 'ArrowUp').at).toBe(0);
    expect(step(rows, none, 3, 'Home').at).toBe(0);
    expect(step(rows, none, 0, 'End').at).toBe(5);
  });

  it('goes in with Right and out with Left, folding and unfolding on the way', () => {
    expect(step(rows, none, 1, 'ArrowRight').at).toBe(2);
    expect(step(rows, none, 2, 'ArrowRight')).toEqual({ at: 2, folded: none });
    const folded = step(rows, none, 1, 'ArrowLeft');
    expect(folded.at).toBe(1);
    expect([...folded.folded]).toEqual([1]);
    expect(reachable(rows, folded.folded)).toEqual([0, 1, 4, 5]);
    expect(step(rows, folded.folded, 1, 'ArrowDown').at).toBe(4);
    expect(step(rows, folded.folded, 1, 'ArrowLeft').at).toBe(0);
    const unfolded = step(rows, folded.folded, 1, 'ArrowRight');
    expect([...unfolded.folded]).toEqual([]);
    expect(step(rows, none, 3, 'ArrowLeft').at).toBe(1);
  });

  it('from a row folding hides (a faint node clicked), unfolds to it and moves on from it', () => {
    const folded = new Set([0, 1]);
    expect([...unfoldTo(rows, folded, 2)]).toEqual([]);
    expect(unfoldTo(rows, folded, 0)).toBe(folded);
    const next = step(rows, folded, 2, 'ArrowDown');
    expect(next.at).toBe(3);
    expect([...next.folded]).toEqual([]);
    expect(step(rows, new Set([1]), 3, 'ArrowUp').at).toBe(2);
  });

  it('never goes into a reference: what is under it is listed under its own row', () => {
    expect(step(rows, none, 4, 'ArrowRight').at).toBe(5);
    expect(step(rows, none, 5, 'ArrowRight')).toEqual({ at: 5, folded: none });
  });

  it('says each row’s place among the rows beside it', () => {
    expect(placeOf(rows, 0)).toEqual({ position: 1, size: 1 });
    expect(placeOf(rows, 1)).toEqual({ position: 1, size: 2 });
    expect(placeOf(rows, 4)).toEqual({ position: 2, size: 2 });
    expect(placeOf(rows, 3)).toEqual({ position: 2, size: 2 });
    expect(placeOf(rows, 5)).toEqual({ position: 1, size: 1 });
  });

  it('shows faint only the nodes no row reached shows', () => {
    // G3 is still reached as the reference under C1.
    expect([...hiddenNodes(rows, new Set([1]))]).toEqual([2]);
    expect([...hiddenNodes(rows, new Set([0]))].sort()).toEqual([1, 2, 3, 4]);
  });
});

describe('pan and zoom', () => {
  const size = { width: 800, height: 600 };

  it('fits the whole drawing, centred, never larger than drawn', () => {
    const big = fit([0, 0, 1600, 600], size, 0);
    expect(big.scale).toBe(0.5);
    expect(viewBox(big, size)).toBe('0 -300 1600 1200');
    expect(fit([0, 0, 100, 100], size).scale).toBe(1);
    expect(shows(fit([10, 20, 3000, 2000], size), [10, 20, 3000, 2000], size)).toBe(true);
  });

  it('fits a drawing wider than the zoom’s floor allows, and zooms from there without a jump', () => {
    const huge: [number, number, number, number] = [0, 0, 20000, 600];
    const whole = fit(huge, size);
    expect(whole.scale).toBeLessThan(0.05);
    expect(shows(whole, huge, size)).toBe(true);
    expect(zoomAt(whole, ZOOM_STEP, { x: 0, y: 0 }).scale).toBeCloseTo(whole.scale * ZOOM_STEP);
    expect(zoomAt(whole, 1 / ZOOM_STEP, { x: 0, y: 0 }).scale).toBe(whole.scale);
  });

  it('zooms about a point that stays where it is, and pans with the pointer', () => {
    const view = { x: 100, y: 50, scale: 1 };
    const zoomed = zoomAt(view, 2, { x: 200, y: 100 });
    expect(zoomed.scale).toBe(2);
    expect(zoomed.x + 200 / zoomed.scale).toBeCloseTo(view.x + 200 / view.scale);
    expect(zoomed.y + 100 / zoomed.scale).toBeCloseTo(view.y + 100 / view.scale);
    expect(zoomAt(view, 1000, { x: 0, y: 0 }).scale).toBe(4);
    expect(panBy({ x: 0, y: 0, scale: 2 }, 100, -50)).toEqual({ x: -50, y: 25, scale: 2 });
  });

  it('moves as little as it takes to show a node, and centres one larger than the view', () => {
    const view = { x: 0, y: 0, scale: 1 };
    expect(reveal(view, [100, 100, 50, 50], size)).toEqual(view);
    expect(reveal(view, [900, 100, 50, 50], size)).toEqual({ x: 174, y: 0, scale: 1 });
    expect(reveal(view, [-100, 100, 50, 50], size)).toEqual({ x: -124, y: 0, scale: 1 });
    expect(reveal(view, [0, 0, 2000, 50], size).x).toBe(600);
  });
});

describe('the drawing built', () => {
  it('holds only what a drawing has: no script, event, style, link or foreign object', () => {
    for (const name of ['class', 'id', 'points', 'viewBox', 'font-size', 'aria-labelledby', 'xml:lang', 'xml:space', 'role']) {
      expect(builds(name), name).toBe(true);
    }
    for (const name of ['onclick', 'ONLOAD', 'style', 'href', 'xlink:href', 'xmlns', 'xmlns:x', 'a b']) {
      expect(builds(name), name).toBe(false);
    }
    for (const name of ['svg', 'g', 'text', 'polygon', 'path']) expect(buildsElement(name), name).toBe(true);
    for (const name of ['script', 'foreignObject', 'a', 'use', 'image', 'style', 'iframe']) expect(buildsElement(name), name).toBe(false);
  });
});

describe('the words (DX23)', () => {
  it('are English, or Japanese for ja', () => {
    expect(wordsFor('ja').goal).toBe('ゴール');
    expect(wordsFor('ja-JP').fit).toBe('全体を表示');
    expect(wordsFor('en').goal).toBe('Goal');
    expect(wordsFor('sv').goal).toBe('Goal');
  });

  it('name a node by its kind, identifier, marks and text', () => {
    const en = wordsFor('en');
    expect(nodeLabel(en, node('n', 'G1', { name: ' Safe ', undeveloped: true }))).toBe('Goal G1 (Undeveloped): Safe');
    expect(nodeLabel(en, node('n', 'S1', { kind: 'strategy', statement: 'Argue' }))).toBe('Strategy S1: Argue');
    // To be supported by contract (M9); a page written before it was has no such field.
    expect(nodeLabel(en, node('n', 'G2', { name: 'Braking', supportedByContract: true }))).toBe('Goal G2 (To be supported by contract): Braking');
    expect(nodeLabel(wordsFor('ja'), node('n', 'G2', { name: '制動', supportedByContract: true }))).toBe('ゴール G2 (契約による支持予定): 制動');
    expect(kindWords(en, { kind: 'goal', away: { module: 'M' } })).toBe('Away goal');
    expect(kindWords(wordsFor('ja'), { kind: 'goal', away: { module: 'M' } })).toBe('外部ゴール');
  });

  it('are the same keys in both languages', () => {
    expect(Object.keys(wordsFor('ja')).sort()).toEqual(Object.keys(wordsFor('en')).sort());
  });
});

describe('DATUM stays out (DX20)', () => {
  const folder = resolve(__dirname);
  const sources = readdirSync(folder).filter((name) => /\.(ts|css)$/.test(name) && !name.endsWith('.test.ts'));

  it('the viewer imports nothing but its own modules', () => {
    expect(sources.length).toBeGreaterThan(4);
    for (const name of sources) {
      const text = readFileSync(resolve(folder, name), 'utf-8');
      const imported = [...text.matchAll(/(?:import|export)[^'"]*from\s*['"]([^'"]+)['"]|import\s*\(\s*['"]([^'"]+)['"]|@import\s+['"]?([^'";]+)/g)].map(
        (match) => match[1] ?? match[2] ?? match[3],
      );
      for (const specifier of imported) expect(specifier, `${name}: ${specifier}`).toMatch(/^\.\/[\w.]+$/);
      expect(text, name).not.toMatch(/@assurance-forge|datum-|--datum|\/design\b|\.\.\//i);
    }
  });

  it('the built viewer is one script the page can hold, with nothing of DATUM or React in it', async () => {
    const { script, style } = await import('virtual:af-viewer');
    expect(script.length).toBeGreaterThan(1000);
    expect(script.toLowerCase()).not.toContain('</script');
    expect(script).not.toContain('<!--');
    expect(style.toLowerCase()).not.toContain('</style');
    expect(script).not.toMatch(/\bimport\s*\(|\brequire\s*\(|^import\s/m);
    for (const word of ['@assurance-forge', 'datum-', '--datum', 'react']) {
      expect(script.toLowerCase(), word).not.toContain(word);
      expect(style.toLowerCase(), word).not.toContain(word);
    }
  }, 60_000);
});
