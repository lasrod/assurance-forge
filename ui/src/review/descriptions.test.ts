import { describe, expect, it } from 'vitest';
import type { DiagramEdge, Review } from '../core/Core';
import { describedFiled, descriptionNames } from './descriptions';

const acp = (claim: string, text: string, inPackage: string | null = null) => ({ claim, package: inPackage, label: { text } }) as DiagramEdge['acps'][number];
const edges = [{ acps: [acp('_a', 'ACP1'), acp('_goal', 'ACP2')] }, { acps: [acp('_far', 'ACP3[Confidence]', 'pkg')] }];
const outline = [{ id: '_goal' }];
const filed = (id: string, identifier: string | null, kind: string | null = null, state = 'current') => ({ node: { id, identifier, kind }, state: { state } });
const review = (marks: unknown[], assessments?: unknown[]) => ({ findings: [], marks, assessments }) as unknown as Review;

describe('descriptionNames', () => {
  it('names a description by its identifier, and no ACP that names a goal', () => {
    expect([...descriptionNames(outline, edges, null)]).toEqual([['_a', 'ACP1']]);
  });

  it('adds one only the review names, not a node, nor one that is gone', () => {
    const held = review([filed('_b', 'ACP4'), filed('_goal', 'ACP2', 'goal'), filed('_gone', null, null, 'orphaned')], [filed('_c', 'ACP5')]);
    expect([...descriptionNames(outline, edges, held)]).toEqual([
      ['_a', 'ACP1'],
      ['_b', 'ACP4'],
      ['_c', 'ACP5'],
    ]);
  });
});

describe('describedFiled', () => {
  it('gives those with something filed on them, an assessment too', () => {
    const names = new Map([
      ['_a', 'ACP1'],
      ['_b', 'ACP4'],
    ]);
    expect(describedFiled(null, names)).toEqual([]);
    expect(describedFiled(review([], [filed('_b', 'ACP4')]), names)).toEqual(['_b']);
  });
});
