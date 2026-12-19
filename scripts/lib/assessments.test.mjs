import assert from 'node:assert/strict';
import { test } from 'node:test';

import { cannotJudgeStated, passesLeftOpen, stoppingPackages } from './assessments.mjs';

// The pass reviewer's report as a real session wrote it (#1397, L6a):
// cl_top's wording pass with DIRECT_CONTEXT partial.
const REPORT = `**Node cl_top, pass wording**

Assessments:
- CL.1: no_finding
- CL.4: no_finding
- CL.5: cannot_judge. DIRECT_CONTEXT is partial, with 6 context elements left out.
- RD.5: no_finding

The pass is not marked as nothing found, because CL.5 is cannot_judge.`;

const STOPPING = ['DIRECT_CONTEXT', 'EVIDENCE_ITEM'];

test('the packages that can stop a judgement are a partial one and a required one not implemented', () => {
  assert.deepEqual(
    stoppingPackages([
      { id: 'SELECTED_CLAIM', state: 'available', required: true },
      { id: 'PARENT', state: 'empty', required: true },
      { id: 'DIRECT_CONTEXT', state: 'partial', required: true },
      { id: 'EVIDENCE_ITEM', state: 'not_implemented', required: true },
      { id: 'EVIDENCE_BASIS', state: 'not_implemented', required: false },
      { id: 'STANDARD_LINKS', state: 'not_implemented', required: false },
    ]),
    STOPPING,
  );
  assert.deepEqual(stoppingPackages(undefined), []);
});

test('a guideline is stated cannot_judge only by its id followed by the code, with a package that can stop it', () => {
  assert.deepEqual(cannotJudgeStated(REPORT, ['CL.1', 'CL.4', 'CL.5', 'RD.5'], STOPPING), ['CL.5']);
  for (const line of ['- **CL.5**: `cannot_judge` (DIRECT_CONTEXT partial)', '| CL.5 | cannot judge | DIRECT_CONTEXT partial |', 'CL.5 - cannot-judge: EVIDENCE_ITEM not_implemented', 'CL.5 — Cannot_Judge, DIRECT_CONTEXT']) {
    assert.deepEqual(cannotJudgeStated(line, ['CL.5'], STOPPING), ['CL.5'], line);
  }
  // Said of no guideline, negated, or of a guideline with its own code.
  for (const line of ['CL.5: no_finding; nothing was cannot_judge (DIRECT_CONTEXT)', '- CL.1, CL.5: no_finding (none cannot_judge, DIRECT_CONTEXT)', 'Nothing was cannot_judge.']) {
    assert.deepEqual(cannotJudgeStated(line, ['CL.1', 'CL.5'], STOPPING), [], line);
  }
  assert.deepEqual(cannotJudgeStated('CL.10: cannot_judge (DIRECT_CONTEXT)', ['CL.1'], STOPPING), []);
  assert.deepEqual(cannotJudgeStated(undefined, ['CL.1'], STOPPING), []);
  // Grouped by code, an id at a line's end is not read with the next line.
  assert.deepEqual(cannotJudgeStated('- no_finding: CL.1, CL.4, CL.5\n- cannot_judge: none (DIRECT_CONTEXT)', ['CL.1', 'CL.4', 'CL.5'], STOPPING), []);
  assert.deepEqual(cannotJudgeStated('Judged: CL.1, CL.5\r\n\r\nCannot judge: nothing', ['CL.1', 'CL.5'], STOPPING), []);
  // No package, a package the packet sent available or empty, or one it
  // does not have: a slip, not a result.
  assert.deepEqual(cannotJudgeStated('CL.5: cannot_judge', ['CL.5'], STOPPING), []);
  assert.deepEqual(cannotJudgeStated('CL.5: cannot_judge (PARENT empty)', ['CL.5'], STOPPING), []);
  assert.deepEqual(cannotJudgeStated('CL.5: cannot_judge (DIRECT_CONTEXT partial)', ['CL.5'], []), []);
  assert.deepEqual(cannotJudgeStated('CL.5: cannot_judge (INDIRECT_CONTEXT_X)', ['CL.5'], ['INDIRECT_CONTEXT']), []);
});

test('a pass is left open only when it has no finding, no mark and no guideline stated cannot_judge', () => {
  const perPass = [
    { pass: 'wording', guidelines: ['CL.1', 'CL.5'], findings: 0, marked: false },
    { pass: 'structure', guidelines: ['AR.1'], findings: 0, marked: false },
    { pass: 'sufficiency', guidelines: ['EV.1'], findings: 2, marked: false },
    { pass: 'reasoning', guidelines: ['LF.1'], findings: 0, marked: true },
  ];
  assert.deepEqual(passesLeftOpen(perPass, REPORT, STOPPING).map((entry) => entry.pass), ['structure']);
  assert.deepEqual(passesLeftOpen(perPass, REPORT, []).map((entry) => entry.pass), ['wording', 'structure']);
  assert.deepEqual(passesLeftOpen(perPass, null, STOPPING).map((entry) => entry.pass), ['wording', 'structure']);
});
