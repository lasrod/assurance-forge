// How the challenge trial's findings are judged (ui/scripts/challenge-judging.mjs):
// the outline the judges read, their brief, and their calls merged.
// Run by hand: node --test ui/scripts/challenge-judging.test.mjs

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { brief, mergeJudges, outline, spotCheck } from './challenge-judging.mjs';

const row = (level, id, identifier, kind, text, reference = false) => ({ level, node: { id, identifier, kind }, text, reference });

test('the outline puts each node under its parent, a context in context of it, and marks the undeveloped', () => {
  const rows = [
    row(1, 'goal_top', 'G1', 'goal', 'The doors are acceptably safe'),
    row(2, 'c1', 'C1', 'context', 'Eight PD-B doors'),
    row(2, 's1', 'S1', 'strategy', 'Argument across H1 to H4'),
    row(3, 'a1', 'A1', 'assumption', 'The log is\ncomplete'),
    row(3, 'g2', 'G2', 'goal', 'H1 is mitigated'),
    row(4, 'sn6', 'Sn6', 'solution', 'EV-07', true),
    row(3, 'g10', 'G10', 'goal', 'Below 0 °C'),
  ];
  assert.equal(
    outline(rows, new Set(['g10'])),
    [
      '**G1** (goal): The doors are acceptably safe',
      '  - (in context of) **C1** (context): Eight PD-B doors',
      '  - **S1** (strategy): Argument across H1 to H4',
      '    - (in context of) **A1** (assumption): The log is complete',
      '    - **G2** (goal): H1 is mitigated',
      '      - **Sn6** (solution): EV-07',
      '    - **G10** (goal) [undeveloped]: Below 0 °C',
      '',
    ].join('\n'),
  );
});

test("the brief names the run's files, the key by its path, and the rule for While it builds", () => {
  const stages = [
    { name: 'challenge', defects: 10, rest: ['F2', 'F4'], findings: 68 },
    { name: 'while', defects: 0, rest: ['F1', 'F2', 'F3'], findings: 3 },
  ];
  const text = brief({ out: 'C:/tmp/run', repo: 'C:/src/af', stages });
  assert.match(text, /C:\/src\/af\/testdata\/authoring\/challenge-trial\/planted-defects\.md/);
  assert.match(text, /C:\/tmp\/run\/judging\/challenged-case-outline\.md/);
  assert.match(text, /C:\/tmp\/run\/judging\/while-built-case-outline\.md/);
  assert.match(text, /10 defects and 2 findings in `challenge`, 3 findings in `while`/);
  assert.match(text, /answered later, with a node added after, is `real`/);
  assert.match(text, /true \*because the\ndocuments say so\*/);
  // With the while stage alone: no defects, no key.
  const alone = brief({ out: 'C:/tmp/run', repo: 'C:/src/af', stages: [stages[1]] });
  assert.doesNotMatch(alone, /planted-defects/);
  assert.match(alone, /^1\. \*\*Every other finding\*\* of the while stage:/m);
  assert.match(alone, /Every id must be present: 3 findings in `while`/);
});

/** A judge's file: `calls` as { id: verdict } or { id: [verdict, confidence] }. */
const judge = (letter, defects, challenge, building, unmatched = {}) => {
  const entry = (value) => {
    const [verdict, confidence] = Array.isArray(value) ? value : [value, 'high'];
    return { verdict, confidence, reason: `${letter} says ${verdict}` };
  };
  const map = (calls) => Object.fromEntries(Object.entries(calls).map(([id, value]) => [id, entry(value)]));
  const own = map(defects);
  for (const [defect, findings] of Object.entries(unmatched)) own[defect].unmatched_findings = findings;
  return { judge: letter, challenge: { defects: own, findings: map(challenge) }, while: { findings: map(building) } };
};

test("the judges' calls as one: agreed taken, refuted or duplicate as duplicate, real or not left to the maintainer", () => {
  const a = judge('A', { D1: 'found', D2: 'found' }, { F5: 'real', F6: 'refuted', F8: 'real' }, { F1: 'refuted', F2: ['real', 'low'], F3: 'duplicate' }, { D2: ['F7', 'F9'] });
  const b = judge('B', { D1: 'found', D2: 'missed' }, { F5: 'real', F6: 'duplicate', F8: 'refuted' }, { F1: 'refuted', F2: 'real', F3: 'duplicate' }, { D2: ['F7'] });
  const merged = mergeJudges(a, b);
  assert.equal(merged.calls, 8);
  assert.equal(merged.agreed, 5);
  assert.equal(merged.rate, 62.5);
  assert.deepEqual(merged.bySplit, { 'found or missed': 1, 'refuted or duplicate': 1, 'real or not': 1 });
  assert.deepEqual(merged.suggested, {
    // D2 split: left out. F7 both name as stating D2: its id. F9 only one: not.
    challenge: { defects: { D1: 'found' }, findings: { F5: 'real', F6: 'duplicate', F7: 'D2' } },
    while: { defects: {}, findings: { F1: 'refuted', F2: 'real', F3: 'duplicate' } },
  });
  // The spot check: the defects, the splits, the low, and agreed calls drawn the same each time.
  const page = spotCheck(a, b, merged, 'C:/tmp/run', 2);
  assert.match(page, /The judges agreed on 5 of 8 calls \(62\.5 %\)/);
  assert.match(page, /## The planted defects \(2\)/);
  assert.match(page, /## Where the judges split \(3\)/);
  assert.match(page, /## Low confidence \(1\)\n\n- \*\*while F2\*\*\n {2}- A: real \(low\): A says real/);
  assert.match(page, /## Agreed, drawn at random \(2\)/);
  assert.equal(spotCheck(a, b, merged, 'C:/tmp/run', 2), page);
  // A stage one judge left out is counted, each of its calls a split.
  const { while: left, ...withoutWhile } = a;
  const short = mergeJudges(withoutWhile, b);
  assert.equal(left.findings.F1.verdict, 'refuted');
  assert.equal(short.calls, 8);
  assert.equal(short.bySplit['one judge gave none'], 3);
  assert.deepEqual(short.suggested.while, { defects: {}, findings: {} });
});
