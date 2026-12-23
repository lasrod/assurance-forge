// The interactive page's viewer (X3 of docs/roadmap/diagram-export.md): what
// it reads, how links name a node (DX21), the keyboard tree (DX13), pan and
// zoom, what it builds of the drawing, its words (DX23), and that it holds
// nothing of DATUM (DX20). The page itself is tried in the browsers
// (e2e/interactive-export.spec.ts).

// It reads its folder from disk, under Node: the tests have Node's types
// (tsconfig.test.json), the interface's own code does not (tsconfig.app.json).

import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

import { builds, buildsElement } from './build';
import { distinctNodes, glossaryOf, isUnread, readData, statementParts, termLabel, viewsOf, type DiagramData, type DiagramNode, type Row } from './data';
import { linksOf } from './links';
import { placeOf, reachable, rowOfNode, step, toggle, unfoldTo } from './tree';
import { fit, panBy, reveal, shows, viewBox, zoomAt, ZOOM_STEP } from './view';
import { tipTop, viewHolding, viewOf } from './viewer';
import { kindAndMarks, kindWords, rowLabel, wordsFor } from './words';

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
    const links = linksOf('case', viewsOf(data));
    expect(['g1', 'away', 'bg1'].map((id) => links.write(id))).toEqual(['#case.G1', '#case.away', '#case.BG1']);
    expect(links.read('#case.BG1')).toBe('bg1');
    expect(links.read('#case.away')).toBe('away');
    // Two elements of one identifier, each repeated, are named by their SACM ids.
    const twice = linksOf('case', [{ title: 't', drawing, outline: [], nodes: [node('a', 'G9'), node('b', 'G9'), node('c', 'G9', { away: { module: 'M' } })] }]);
    expect(['a', 'b', 'c'].map((id) => twice.write(id))).toEqual(['#case.a', '#case.b', '#case.c']);
  });

  it('read a link in the module shown first, so modules that number alike each keep their identifiers (DX21)', () => {
    const view = (title: string, id: string, nodes: DiagramNode[]) => ({ title, module: { id, identifier: title }, drawing, outline: [], nodes });
    const braking = view('Braking', 'pkg_b', [node('b_g1', 'G1'), node('b_g2', 'G2')]);
    const vehicle = view('Vehicle', 'pkg_v', [node('v_g1', 'G1'), node('v_s1', 'S1')]);
    // Braking shown, Vehicle a view beside it: G1 is Braking's; Vehicle's G1 is named by its SACM id.
    const shown = linksOf('case', [braking, vehicle]);
    expect(shown.read('#case.G1')).toBe('b_g1');
    expect(shown.write('b_g1')).toBe('#case.G1');
    expect(shown.write('v_g1')).toBe('#case.v_g1');
    expect(shown.read('#case.v_g1')).toBe('v_g1');
    // An identifier only another view holds names its node there.
    expect(shown.read('#case.S1')).toBe('v_s1');
    expect(shown.write('v_s1')).toBe('#case.S1');
    expect(shown.read('#case.NOPE')).toEqual({ missing: 'NOPE' });
    expect(shown.read('#other.G1')).toBeNull();
    // The whole case shown, holding both: G1 names neither, and each is named by its SACM id.
    const whole = { title: 'Whole', drawing, outline: [], nodes: [...braking.nodes, ...vehicle.nodes] };
    const both = linksOf('case', [whole, braking, vehicle]);
    expect(both.read('#case.G1')).toEqual({ missing: 'G1' });
    expect([both.write('b_g1'), both.write('v_g1'), both.write('b_g2')]).toEqual(['#case.b_g1', '#case.v_g1', '#case.G2']);
    // An away element repeating BG1's identifier: the identifier names BG1 (X4).
    expect(linksOf('case', viewsOf(data)).read('#case.BG1')).toBe('bg1');
    expect(linksOf('case', viewsOf(data)).write('away')).toBe('#case.away');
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

  it('open a module’s architecture view or its argument view, a mixed module having both (CA9, CA13)', () => {
    const module = { id: 'pkg_s', identifier: 'System' };
    const views = [
      { title: 'Architecture', architecture: true, drawing, outline: [], nodes: [node('pkg_s', 'System', { kind: 'module', opens: { package: 'pkg_s', architecture: true, areas: [] } })] },
      { title: 'System', module, drawing, outline: [], nodes: [node('sg1', 'SG1')] },
      { title: 'System architecture', module, architecture: true, drawing, outline: [], nodes: [node('pkg_v', 'Vehicle', { kind: 'module' })] },
    ];
    expect(viewOf(views, 'pkg_s')).toBe(1);
    expect(viewOf(views, 'pkg_s', true)).toBe(2);
    expect(viewOf(views, 'pkg_v')).toBe(-1);
    expect(viewsOf({ ...data, architecture: true })[0].architecture).toBe(true);
    expect(kindWords(wordsFor('en'), { kind: 'module' })).toBe('Module');
    expect(kindWords(wordsFor('ja'), { kind: 'contract' })).toBe('契約モジュール');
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
  const one = (nodes: DiagramNode[]) => linksOf('case', [{ title: 't', drawing: { name: 'svg', attributes: {}, children: [] }, outline: [], nodes }]);
  const nodes = [node('n1', 'G1'), node('n2', 'G2'), node('n3', 'G2'), node('n4', ''), node('n.5', 'ゴール 5')];
  const links = one(nodes);

  it('name a node by its identifier, or by its SACM id where it has none or shares it', () => {
    expect(links.write('n1')).toBe('#case.G1');
    expect(links.write('n2')).toBe('#case.n2');
    expect(links.write('n4')).toBe('#case.n4');
    expect(links.write('n.5')).toBe(`#case.${encodeURIComponent('ゴール 5')}`);
    expect(links.write('nowhere')).toBeNull();
  });

  it('are read back to the node they name, by identifier first', () => {
    for (const each of nodes) expect(links.read(links.write(each.id) ?? '')).toBe(each.id);
    expect(links.read('#case.n1')).toBe('n1');
    expect(links.read('#case.G9')).toEqual({ missing: 'G9' });
    expect(links.read('#case.%E0%A4')).toEqual({ missing: '%E0%A4' });
    expect(links.read('#other.G1')).toBeNull();
    expect(links.read('')).toBeNull();
  });

  it('never name another node: a SACM id that is another node’s identifier names none', () => {
    // A shares G1 with B, so falls back to its SACM id, G2, which is C's identifier.
    const clash = one([node('G2', 'G1'), node('b', 'G1'), node('c', 'G2')]);
    expect(clash.write('G2')).toBeNull();
    expect(clash.read('#case.G2')).toBe('c');
    expect(clash.write('b')).toBe('#case.b');
    for (const id of ['b', 'c']) expect(clash.read(clash.write(id) ?? '')).toBe(id);
  });
});

describe('the Argument Navigator’s tree (DX13, decided on 6 December 2026)', () => {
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

  it('from a row collapsing hides, unfolds to it and moves on from it', () => {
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

  it('selects a node on its own row, never a reference, with the rows above it expanded to show it', () => {
    // G3 is listed twice: its own row under S1, and a reference under C1's sibling.
    const collapsed = new Set([0, 1]);
    const selected = rowOfNode(rows, collapsed, 3)!;
    expect(selected.row).toBe(3);
    expect([...selected.folded]).toEqual([]);
    expect(reachable(rows, selected.folded)).toContain(3);
    // A row not collapsed above it is left as it was, the same set.
    expect(rowOfNode(rows, new Set([4]), 2)).toEqual({ row: 2, folded: new Set([4]) });
    expect(rowOfNode(rows, none, 9)).toBeNull();
  });

  it('collapses and expands a row by its chevron, the keys moved to it when they were under it', () => {
    const collapsed = toggle(rows, none, 1, 3);
    expect([...collapsed.folded]).toEqual([1]);
    expect(collapsed.at).toBe(1);
    expect(toggle(rows, none, 1, 4)).toEqual({ at: 4, folded: new Set([1]) });
    expect(toggle(rows, collapsed.folded, 1, 1)).toEqual({ at: 1, folded: new Set() });
    // A leaf and a reference have no chevron to press.
    expect(toggle(rows, none, 2, 0)).toEqual({ at: 0, folded: none });
    expect(toggle(rows, none, 5, 0)).toEqual({ at: 0, folded: none });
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

  it('label a row as the app’s Navigator does, its kind and marks said before it', () => {
    const en = wordsFor('en');
    expect(rowLabel(node('n', 'G1', { name: 'Safe', statement: 'The system is safe.' }))).toBe('Safe');
    // No name, or the identifier again: the statement; neither: nothing beside the identifier.
    expect(rowLabel(node('n', 'S1', { kind: 'strategy', statement: 'Argue' }))).toBe('Argue');
    expect(rowLabel(node('n', 'G2', { name: ' G2 ', statement: 'Hazards are controlled.' }))).toBe('Hazards are controlled.');
    expect(rowLabel(node('n', 'G3', { name: ' ' }))).toBe('');
    expect(kindAndMarks(en, node('n', 'G1', { undeveloped: true }))).toBe('Goal (Undeveloped)');
    expect(kindAndMarks(wordsFor('ja'), node('n', 'S1', { kind: 'strategy' }))).toBe('戦略');
    // To be supported by contract (M9); a page written before it was has no such field.
    expect(kindAndMarks(en, node('n', 'G2', { name: 'Braking', supportedByContract: true }))).toBe('Goal (To be supported by contract)');
    expect(kindAndMarks(wordsFor('ja'), node('n', 'G2', { name: '制動', supportedByContract: true }))).toBe('ゴール (契約による支持予定)');
    // Defeated (DF10): said first, as the cross is over the whole node; a page written before has no such field.
    expect(kindAndMarks(en, node('n', 'G2', { defeated: true, undeveloped: true }))).toBe('Goal (Defeated, Undeveloped)');
    expect(kindAndMarks(wordsFor('ja'), node('n', 'A1', { kind: 'assumption', defeated: true }))).toBe('仮定 (反駁済み)');
    expect(kindAndMarks(en, node('n', 'G2', { away: { module: 'M' }, defeated: true }))).toBe('Away goal (Defeated)');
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

  /** The one module of the app the viewer shares: the app's words for problems (X7), which imports nothing but types. */
  const SHARED = '../i18n/problems';
  /** The canvas's rule for the wheel (#1318), which the viewer shares so a gesture does the same in both. */
  const WHEEL = '../canvas/wheel';
  /** The canvas's polygon grown or shrunk, which the selection's line inside a node shares with the canvas (#1391). */
  const OUTSET = '../canvas/outset';

  /** What a source imports: `from`, a bare import, a dynamic import and a style's `@import`. */
  const importsOf = (text: string) =>
    [...text.matchAll(/(?:import|export)[^'"]*from\s*['"]([^'"]+)['"]|^\s*import\s*['"]([^'"]+)['"]|import\s*\(\s*['"]([^'"]+)['"]|@import\s+['"]?([^'";]+)/gm)].map(
      (match) => match[1] ?? match[2] ?? match[3] ?? match[4],
    );

  it('the viewer imports nothing but its own modules, the app’s words for problems, its rule for the wheel and its polygon grown', () => {
    expect(sources.length).toBeGreaterThan(4);
    for (const name of sources) {
      const text = readFileSync(resolve(folder, name), 'utf-8');
      const imported = importsOf(text);
      for (const specifier of imported) expect(specifier, `${name}: ${specifier}`).toMatch(/^(\.\/[\w.]+|\.\.\/i18n\/problems|\.\.\/canvas\/wheel|\.\.\/canvas\/outset)$/);
      expect(text.replaceAll(`'${SHARED}'`, '').replaceAll(`'${WHEEL}'`, '').replaceAll(`'${OUTSET}'`, ''), name).not.toMatch(/@assurance-forge|datum-|--datum|\/design\b|\.\.\//i);
    }
  });

  it('the app’s words for problems, which the viewer shares (X7), import nothing at run time but a finding’s summary, the slots of quoted texts and how codes are joined, which import nothing', () => {
    const text = readFileSync(resolve(folder, `${SHARED}.ts`), 'utf-8');
    const statements = [...text.matchAll(/^\s*(?:import|export)\b[^;]*\bfrom\b[^;]*;/gm)].map((match) => match[0].trim());
    expect(statements.length).toBeGreaterThan(0);
    // The one rule for a finding's summary (#1031), shared with the Review tab.
    const SUMMARY = "import { findingSummary } from '../shared/findingSummary';";
    // The places of the case's texts in a sentence (#1190).
    const SLOTS = "import { slot, unslotted } from '../shared/slots';";
    // How the codes a problem names are joined (#1239).
    const CODES = "import { codeList } from '../shared/codeList';";
    for (const statement of statements) if (statement !== SUMMARY && statement !== SLOTS && statement !== CODES) expect(statement).toMatch(/^import type\b/);
    expect(text).not.toMatch(/\bimport\s*\(|\brequire\s*\(|@assurance-forge|datum-|--datum|\/design\b|react/i);
    for (const file of ['../shared/findingSummary.ts', '../shared/slots.ts', '../shared/codeList.ts']) {
      // Its code: a comment may say why it is apart.
      const code = readFileSync(resolve(folder, file), 'utf-8').replace(/^\s*\/\/.*$/gm, '');
      expect(code, file).not.toMatch(/^\s*(?:import|export)\b[^;]*\bfrom\b|\bimport\s*\(|\brequire\s*\(|@assurance-forge|datum-|--datum|react/im);
    }
  });

  it('the canvas’s rule for the wheel (#1318) and its polygon grown (#1391), which the viewer shares, import nothing', () => {
    for (const shared of [WHEEL, OUTSET]) {
      const text = readFileSync(resolve(folder, `${shared}.ts`), 'utf-8');
      expect(importsOf(text), shared).toEqual([]);
      // Its code: its comments say why it is as it is.
      const code = text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/.*$/gm, '');
      expect(code, shared).not.toMatch(/\bimport\b|\brequire\s*\(|@assurance-forge|datum-|--datum|react/i);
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

  it("the website kit's viewer is one ES module that defines its element, with nothing of DATUM or React in it (X5)", async () => {
    const { script, style } = await import('virtual:af-viewer-kit');
    expect(script.length).toBeGreaterThan(1000);
    // Its style and faces are found beside it, not at the site's root (DX12).
    expect(script).toContain('import.meta.url');
    expect(script).toContain('af-diagram-1.css');
    expect(script).toContain('customElements');
    expect(script).toContain('"af-diagram"');
    // One file: it imports nothing.
    expect(script).not.toMatch(/\bimport\s*\(|\brequire\s*\(|^import\s|\bimport\s*["'{*]/m);
    // The viewer's style, then the kit's, which sizes the viewer to its element rather than the window.
    expect(style.indexOf(':host')).toBeGreaterThan(style.indexOf('.afv-bar'));
    expect(style.lastIndexOf('height: 100%')).toBeGreaterThan(style.lastIndexOf('height: 100vh'));
    // No size in rem, which in a shadow root is the host page's.
    expect(style).not.toMatch(/[0-9.]rem\b/);
    for (const word of ['@assurance-forge', 'datum-', '--datum', 'react']) {
      expect(script.toLowerCase(), word).not.toContain(word);
      expect(style.toLowerCase(), word).not.toContain(word);
    }
  }, 60_000);
});

describe('a toggletip is kept in the window (WCAG 1.4.13)', () => {
  const term = { top: 300, bottom: 320 };
  it('goes below its term where it fits', () => {
    expect(tipTop(term, 100, 800)).toBe(326);
  });
  it('goes above its term where only that fits', () => {
    expect(tipTop({ top: 600, bottom: 620 }, 300, 800)).toBe(294);
  });
  it('fitting neither above nor below, stays whole in the window', () => {
    expect(tipTop(term, 500, 800)).toBe(292);
  });
  it('taller than the window, starts at its top and scrolls', () => {
    expect(tipTop(term, 1000, 800)).toBe(8);
  });
});
