import { describe, expect, it } from 'vitest';

import type { FindHit, Problem, Problems } from '../core/Core';
import { keyOf, packageOf, problemsInWords, selectedBy } from './results';

const hit = (change: Partial<FindHit>): FindHit => ({ id: 'x1', kind: 'goal', identifier: 'G1', name: null, nameLanguage: null, module: { id: 'm1', identifier: 'M' }, pattern: null, on: [], within: null, point: null, standing: null, parents: [], moreParents: 0, excerpt: null, lacks: [], through: [], connected: [], ...change });
const on = [{ id: 'g2', identifier: 'G2' }];

describe('what a result of Find leads to', () => {
  it('tells apart results of different kinds with one id', () => {
    const keys = [hit({}), hit({ kind: 'term' }), hit({ kind: 'finding' }), hit({ kind: 'caseModule' })].map(keyOf);
    expect(new Set(keys).size).toBe(4);
    expect(keys[0]).toBe('x1');
  });

  it('selects the element, the line, or what a finding is about, and leaves the diagram for a term and a proposal', () => {
    expect(selectedBy(hit({}))).toBe('x1');
    const ends = [{ id: 'g1', identifier: 'G1' }, { id: 'g2', identifier: 'G2' }];
    expect(selectedBy(hit({ kind: 'line', on: ends }))).toBe('x1 g1 g2');
    expect(selectedBy(hit({ kind: 'claimPoint', on: ends, point: { line: 'r1', isDescription: false } }))).toBe('r1 g1 g2');
    expect(selectedBy(hit({ kind: 'claimPoint', on: ends, point: { line: 'r1', isDescription: true } }))).toBe('x1');
    expect(selectedBy(hit({ kind: 'finding', on }))).toBe('g2');
    expect(selectedBy(hit({ kind: 'problem' }))).toBeUndefined();
    expect(selectedBy(hit({ kind: 'term' }))).toBeUndefined();
    expect(selectedBy(hit({ kind: 'proposal', on }))).toBeUndefined();
    expect(selectedBy(hit({ kind: 'caseModule' }))).toBeNull();
  });

  it('is on the diagram of its module, its pattern or itself', () => {
    expect(packageOf(hit({}))).toBe('m1');
    expect(packageOf(hit({ pattern: { id: 'p1', identifier: 'P' } }))).toBe('p1');
    expect(packageOf(hit({ kind: 'caseModule' }))).toBe('x1');
  });
});

it('gives the core each problem in words with its place, but not the findings, which are found themselves', () => {
  const problem = (change: Partial<Problem>): Problem => ({ source: 'gsn', severity: 'warning', code: 'AF-GSN-001', requirement: null, template: null, arguments: [], elements: [{ id: 'g2', identifier: 'G2', kind: 'goal' }], relationship: null, line: null, column: null, repairs: [], ...change });
  const problems: Problems = { revision: 3, reviewRevision: 1, counts: { errors: 0, warnings: 2, infos: 0 }, problems: [problem({ source: 'review' }), problem({})] };
  const given = problemsInWords(problems, 'en');
  expect(given.revision).toBe(3);
  expect(given.problems).toHaveLength(1);
  expect(given.problems[0]).toMatchObject({ place: 1, code: 'AF-GSN-001', elements: ['g2'] });
  expect(given.problems[0]!.text).not.toBe('');
  expect(problemsInWords(problems, 'ja').problems[0]!.text).not.toBe(given.problems[0]!.text);
});
