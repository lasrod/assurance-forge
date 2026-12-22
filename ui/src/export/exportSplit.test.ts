import { beforeEach, describe, expect, it, vi } from 'vitest';

import type { Diagram, OutlineRow } from '../core/Core';
import {
  KEPT_CASES,
  NO_SPLIT,
  candidates,
  caseKey,
  keptAgainst,
  loadSplit,
  readSplit,
  saveSplit,
  splitRequest,
  toggleCut,
  viewKey,
  type KeptSplit,
} from './exportSplit';

const rect = { x: 0, y: 0, width: 10, height: 10 };

function node(id: string, kind: Diagram['nodes'][number]['kind'], away = false): Diagram['nodes'][number] {
  return {
    id,
    copyUnder: null,
    package: null,
    kind,
    shape: { type: 'rectangle', rect },
    text: [
      { text: id, role: 'identifier', x: 0, baseline: 0, width: 1, size: 12, weight: 400 },
      { text: `Name of ${id}`, role: 'name', x: 0, baseline: 0, width: 1, size: 14, weight: 600 },
    ],
    terms: [],
    links: [],
    decorators: [],
    away: away ? ({} as Diagram['nodes'][number]['away']) : null,
    opensModule: null,
    opensArchitecture: false,
    bounds: rect,
  } as Diagram['nodes'][number];
}

function edge(from: string, to: string, kind: Diagram['edges'][number]['kind'] = 'supportedBy'): Diagram['edges'][number] {
  return { relationship: `${from}-${to}`, from, to, toRelationship: false, kind } as Diagram['edges'][number];
}

// G1 supported by S1, S1 by G3 and G2 (in that document order), G2 by Sn1;
// C1 the context of G1; A2 an away goal under S1.
const diagram = {
  nodes: [node('G1', 'goal'), node('S1', 'strategy'), node('G2', 'goal'), node('G3', 'goal'), node('Sn1', 'solution'), node('C1', 'context'), node('A2', 'goal', true)],
  edges: [edge('G1', 'S1'), edge('S1', 'G3'), edge('S1', 'G2'), edge('G2', 'Sn1'), edge('G1', 'C1', 'inContextOf'), edge('S1', 'A2')],
  bounds: rect,
} as unknown as Diagram;

const row = (id: string, level: number): OutlineRow => ({ id, level, kind: 'goal', undeveloped: false, identifier: id, name: null, statement: null, nameLanguage: null, statementLanguage: null, reference: false, module: null, defeated: false, supportedByContract: false, uninstantiated: false, public: false, away: null, reviewable: true, relation: null, lineDefeated: false, line: null });
// The argument's order: G2 before G3.
const outline = [row('G1', 1), row('C1', 2), row('S1', 2), row('G2', 3), row('Sn1', 4), row('G3', 3), row('A2', 3)];

// What the core offers to cut at, in the diagram's order.
const cuts = ['S1', 'G3', 'G2'];

describe('candidates', () => {
  it('offers the nodes the core offers, named from the diagram, in the argument order', () => {
    expect(candidates(diagram, outline, cuts).map((each) => each.id)).toEqual(['S1', 'G2', 'G3']);
    expect(candidates(diagram, outline, cuts)[1]).toEqual({ id: 'G2', identifier: 'G2', name: 'Name of G2', language: null });
  });

  it("gives the name the Navigator's language (#1190)", () => {
    const german = outline.map((each) => (each.id === 'G2' ? { ...each, nameLanguage: 'de', statementLanguage: 'en' } : each));
    expect(candidates(diagram, german, cuts)[1].language).toBe('de');
  });

  it('offers no node the core does not, nor one the diagram does not draw', () => {
    expect(candidates(diagram, outline, ['G2', 'Gone']).map((each) => each.id)).toEqual(['G2']);
    expect(candidates(diagram, outline, [])).toEqual([]);
  });

  it('keeps the diagram order for nodes the outline does not list', () => {
    expect(candidates(diagram, [], cuts).map((each) => each.id)).toEqual(['S1', 'G2', 'G3']);
    expect(candidates(diagram, [row('G3', 1)], cuts).map((each) => each.id)).toEqual(['G3', 'S1', 'G2']);
  });
});

describe('a kept split', () => {
  const offered = candidates(diagram, outline, cuts);

  it('drops the cuts whose node is gone and says how many, ordering the rest as the argument', () => {
    const kept: KeptSplit = { on: true, first: null, cuts: [{ node: 'G3', name: 'Warnings' }, { node: 'Gone', name: null }, { node: 'G2', name: null }] };
    expect(keptAgainst(kept, offered)).toEqual({
      split: { on: true, first: null, cuts: [{ node: 'G2', name: null }, { node: 'G3', name: 'Warnings' }] },
      dropped: 1,
    });
  });

  it('toggles a cut in the argument order, and never at a node not offered', () => {
    let split = toggleCut(NO_SPLIT, 'G3', offered);
    split = toggleCut(split, 'G2', offered);
    expect(split.cuts.map((cut) => cut.node)).toEqual(['G2', 'G3']);
    expect(toggleCut(split, 'G2', offered).cuts.map((cut) => cut.node)).toEqual(['G3']);
    expect(toggleCut(split, 'Sn1', offered)).toBe(split);
  });

  it('asks the core with each fragment named, the user’s name or the default, and nothing when off or uncut', () => {
    const split: KeptSplit = { on: true, first: '  ', cuts: [{ node: 'G2', name: 'Barriers' }, { node: 'G3', name: null }] };
    expect(splitRequest(split, (n) => `Diagram ${n}`)).toEqual({
      first: 'Diagram 1',
      cuts: [
        { node: 'G2', name: 'Barriers' },
        { node: 'G3', name: 'Diagram 3' },
      ],
    });
    expect(splitRequest({ ...split, on: false }, String)).toBeNull();
    expect(splitRequest({ ...split, cuts: [] }, String)).toBeNull();
  });

  it('reads what is stored, and nothing that is not a split', () => {
    expect(readSplit({ on: true, first: 'Top', cuts: [{ node: 'G2', name: '' }, { node: 'G2' }, { node: 3 }, 'x'] })).toEqual({
      on: true,
      first: 'Top',
      cuts: [{ node: 'G2', name: null }],
    });
    expect(readSplit('nonsense')).toEqual(NO_SPLIT);
    expect(readSplit(null)).toEqual(NO_SPLIT);
  });
});

describe('kept per user and case', () => {
  // The page's storage, as a browser keeps it.
  beforeEach(() => {
    const stored = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
      removeItem: (key: string) => stored.delete(key),
    });
  });

  it('keeps a split by case and diagram, apart from any other', () => {
    const one = caseKey('brake.sacm.xmi', 'case_1');
    const other = caseKey('brake.sacm.xmi', 'case_2');
    const split: KeptSplit = { on: true, first: null, cuts: [{ node: 'G2', name: 'Barriers' }] };
    saveSplit(one, viewKey(null), split, 1);
    expect(loadSplit(one, viewKey(null))).toEqual(split);
    expect(loadSplit(one, viewKey('pkg_1'))).toEqual(NO_SPLIT);
    expect(loadSplit(other, viewKey(null))).toEqual(NO_SPLIT);
    saveSplit(one, viewKey('pkg_1'), NO_SPLIT, 2);
    expect(loadSplit(one, viewKey(null))).toEqual(split);
  });

  it('keeps only the latest cases', () => {
    for (let n = 0; n <= KEPT_CASES; n += 1) saveSplit(caseKey(`${n}.sacm.xmi`, null), '', { on: true, first: null, cuts: [] }, n);
    expect(loadSplit(caseKey('0.sacm.xmi', null), '').on).toBe(false);
    expect(loadSplit(caseKey(`${KEPT_CASES}.sacm.xmi`, null), '').on).toBe(true);
  });

  it('reads nothing from storage that is not its own', () => {
    localStorage.setItem('assurance-forge.export-split.v1', '{not json');
    expect(loadSplit('a', '')).toEqual(NO_SPLIT);
  });
});
