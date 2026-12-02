import { describe, expect, it } from 'vitest';
import { translate, type MessageKey } from './i18n/messages';
import { nodesUnder, requestId, requestNodes, requestSentence, wholeCase } from './reviewRequest';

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

describe('the sentence pasted into the agent’s chat (DL16)', () => {
  it('names the request and what it covers', () => {
    expect(requestId(1)).toBe('R1');
    expect(requestSentence({ id: 'R1', scope: 'element', nodes: ['G2'] }, 'Goal G2', t)).toBe(
      'Review the elements I asked for in Assurance Forge (request R1: Goal G2).',
    );
    expect(requestSentence({ id: 'R2', scope: 'branch', nodes: ['G2', 'Sn1', 'C1'] }, 'Goal G2', t)).toBe(
      'Review the elements I asked for in Assurance Forge (request R2: Goal G2 and the 2 elements under it).',
    );
    expect(requestSentence({ id: 'R3', scope: 'branch', nodes: ['G2', 'Sn1'] }, 'Goal G2', t)).toBe(
      'Review the elements I asked for in Assurance Forge (request R3: Goal G2 and the element under it).',
    );
    expect(requestSentence({ id: 'R4', scope: 'case', nodes: ['G1', 'G2'] }, 'Goal G2', t)).toBe(
      'Review the elements I asked for in Assurance Forge (request R4: the whole case, 2 elements).',
    );
  });

  it('in Japanese', () => {
    const ja = (key: MessageKey, values?: Record<string, string | number>) => translate('ja', key, values);
    expect(requestSentence({ id: 'R1', scope: 'element', nodes: ['G2'] }, 'ゴール G2', ja)).toBe(
      'Assurance Forge で依頼した要素をレビューしてください（依頼 R1：ゴール G2）。',
    );
  });
});
