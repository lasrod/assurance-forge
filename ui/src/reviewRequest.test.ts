import { describe, expect, it } from 'vitest';
import { translate, type MessageKey } from './i18n/messages';
import type { Review } from './core/Core';
import { nodesUnder, requestId, requestNodes, requestProgress, requestWhat, wholeCase } from './reviewRequest';

const row = (id: string, level: number, reference = false) => ({ id, level, reference });

// G1 ─ S1 ─ G2 ─ Sn1
//           │    └ C1 (its own row; also under G3, as a reference)
//           └ G3 ─ Sn2
//                └ ↪ C1
// G9 (a second tree)
const ROWS = [
  row('G1', 1),
  row('S1', 2),
  row('G2', 3),
  row('Sn1', 4),
  row('C1', 4),
  row('G3', 3),
  row('Sn2', 4),
  row('C1', 4, true),
  row('G9', 1),
];

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

describe('which nodes a review request covers (DL16)', () => {
  it('everything under a node, as the navigator nests it, in its order', () => {
    expect(nodesUnder(ROWS, 'G1')).toEqual(['S1', 'G2', 'Sn1', 'C1', 'G3', 'Sn2']);
    expect(nodesUnder(ROWS, 'G2')).toEqual(['Sn1', 'C1']);
    expect(nodesUnder(ROWS, 'Sn1')).toEqual([]);
    expect(nodesUnder(ROWS, 'unknown')).toEqual([]);
  });

  it('a node under it by a second parent, with what is under that node', () => {
    // C1 is G3's too: listed once, by its own row's place.
    expect(nodesUnder(ROWS, 'G3')).toEqual(['C1', 'Sn2']);
    const shared = [row('G1', 1), row('G2', 2), row('S2', 3), row('Sn1', 4), row('G3', 2), row('S2', 3, true)];
    expect(nodesUnder(shared, 'G3')).toEqual(['S2', 'Sn1']);
  });

  it('the element first, then what the scope adds', () => {
    expect(requestNodes(ROWS, 'G2', 'element')).toEqual(['G2']);
    expect(requestNodes(ROWS, 'G2', 'branch')).toEqual(['G2', 'Sn1', 'C1']);
    expect(requestNodes(ROWS, 'G2', 'case')).toEqual(['G1', 'S1', 'G2', 'Sn1', 'C1', 'G3', 'Sn2', 'G9']);
    expect(wholeCase(ROWS)).toHaveLength(8);
  });
});

describe('what a request covers, and how far it has come (DL16)', () => {
  it('names the request and what it covers', () => {
    expect(requestId(1)).toBe('R1');
    expect(requestWhat({ scope: 'element', nodes: ['G2'] }, 'Goal G2', t)).toBe('Goal G2');
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1', 'C1'] }, 'Goal G2', t)).toBe('Goal G2 and the 2 under it');
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1'] }, 'Goal G2', t)).toBe('Goal G2 and the one under it');
    expect(requestWhat({ scope: 'case', nodes: ['G1', 'G2'] }, 'Goal G2', t)).toBe('the whole case');
  });

  it('in Japanese', () => {
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    expect(requestWhat({ scope: 'branch', nodes: ['G2', 'Sn1', 'C1'] }, 'ゴール G2', ja)).toBe('ゴール G2 とその下の 2 件');
  });

  const element = (id: string) => ({ id, identifier: id, kind: 'goal' as const });
  const mark = (node: string, at: number) => ({ node: element(node), at }) as Review['marks'][number];
  const finding = (node: string, filedAt: number) => ({ node: element(node), filedAt }) as Review['findings'][number];

  it('a node is checked by a mark or a finding made at or after the request, by anyone', () => {
    const ask = { nodes: ['G2', 'Sn1', 'C1'], at: 1000 };
    expect(requestProgress(ask, null)).toEqual({ nodes: ['G2', 'Sn1', 'C1'], checked: new Set(), done: false });
    const review = {
      // Before the request: not this one's.
      marks: [mark('G2', 999), mark('Sn1', 1000)],
      findings: [finding('C1', 999), finding('G9', 2000)],
    };
    const before = requestProgress(ask, review);
    expect([...before.checked]).toEqual(['Sn1']);
    expect(before.done).toBe(false);
    const after = requestProgress(ask, { ...review, findings: [...review.findings, finding('G2', 1500), finding('C1', 1600)] });
    expect([...after.checked]).toEqual(['G2', 'Sn1', 'C1']);
    expect(after.done).toBe(true);
  });

  it('leaves out a node no packet is of', () => {
    const progress = requestProgress({ nodes: ['G2', 'N1'], at: 0 }, { marks: [mark('G2', 1)], findings: [] }, new Set(['N1']));
    expect(progress).toEqual({ nodes: ['G2'], checked: new Set(['G2']), done: true });
    // Nothing that can be reviewed is never done.
    expect(requestProgress({ nodes: ['N1'], at: 0 }, null, new Set(['N1'])).done).toBe(false);
  });
});
