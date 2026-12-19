import assert from 'node:assert/strict';
import { test } from 'node:test';

import { cannotJudgeStated, passesLeftOpen } from './assessments.mjs';

// The pass reviewer's report as a real session wrote it (#1397, L6a):
// cl_top's wording pass with DIRECT_CONTEXT partial.
const REPORT = `**Node cl_top, pass wording**

Assessments:
- CL.1: no_finding
- CL.4: no_finding
- CL.5: cannot_judge. DIRECT_CONTEXT is partial, with 6 context elements left out.
- RD.5: no_finding

The pass is not marked as nothing found, because CL.5 is cannot_judge.`;

test('a guideline is stated cannot_judge only by its id followed by the code', () => {
  assert.deepEqual(cannotJudgeStated(REPORT, ['CL.1', 'CL.4', 'CL.5', 'RD.5']), ['CL.5']);
  for (const line of ['- **CL.5**: `cannot_judge` (CHILDREN partial)', '| CL.5 | cannot judge | partial |', 'CL.5 - cannot-judge', 'CL.5 — Cannot_Judge']) {
    assert.deepEqual(cannotJudgeStated(line, ['CL.5']), ['CL.5'], line);
  }
  // Said of no guideline, negated, or of a guideline with its own code.
  for (const line of ['CL.5: no_finding; nothing was cannot_judge', '- CL.1, CL.5: no_finding (none cannot_judge)', 'Nothing was cannot_judge.']) {
    assert.deepEqual(cannotJudgeStated(line, ['CL.1', 'CL.5']), [], line);
  }
  assert.deepEqual(cannotJudgeStated('CL.10: cannot_judge', ['CL.1']), []);
  // Grouped by code, an id at a line's end is not read with the next line.
  assert.deepEqual(cannotJudgeStated('- no_finding: CL.1, CL.4, CL.5\n- cannot_judge: none', ['CL.1', 'CL.4', 'CL.5']), []);
  assert.deepEqual(cannotJudgeStated('Judged: CL.1, CL.5\r\n\r\nCannot judge: nothing', ['CL.1', 'CL.5']), []);
  assert.deepEqual(cannotJudgeStated(undefined, ['CL.1']), []);
});

test('a pass is left open only when it has no finding, no mark and no guideline stated cannot_judge', () => {
  const perPass = [
    { pass: 'wording', guidelines: ['CL.1', 'CL.5'], findings: 0, marked: false },
    { pass: 'structure', guidelines: ['AR.1'], findings: 0, marked: false },
    { pass: 'sufficiency', guidelines: ['EV.1'], findings: 2, marked: false },
    { pass: 'reasoning', guidelines: ['LF.1'], findings: 0, marked: true },
  ];
  assert.deepEqual(passesLeftOpen(perPass, REPORT).map((entry) => entry.pass), ['structure']);
  assert.deepEqual(passesLeftOpen(perPass, null).map((entry) => entry.pass), ['wording', 'structure']);
});
