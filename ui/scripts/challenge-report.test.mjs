// The challenge trial's report.json (ui/scripts/challenge-report.mjs): a
// stage run alone merges into the report, and a lost report is made again
// from the stages' files. Run by hand: node --test ui/scripts/challenge-report.test.mjs

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mergeReport, sessions, stagesFromFiles } from './challenge-report.mjs';

const check = (what, ok = true) => ({ what, ok, detail: '' });
const session = (label, turns, cost, seconds, ms) => ({ label, exitCode: 0, seconds, turns, cost, agents: 0, results: ms === undefined ? [] : [{ turns, cost, ms }] });

test('score run alone keeps the paid stages before it, as run 1 did not', () => {
  const paid = {
    dry: false,
    stages: { build: { sessions: [session('builder', 67, 2.88, 698)] }, plant: { planted: ['D2'], left: [] }, challenge: { session: session('challenger', 41, 6.89, 1320) }, while: { sessions: [] }, score: { challenge: { found: 9 } } },
    checks: [check('fixture has hazard-log.txt')],
  };
  const now = { dry: false, stages: { score: { challenge: { found: 10 } } }, checks: [check('af-mcp built, to read the saved cases')] };
  const merged = mergeReport(paid, now, '2026-12-10T21:10:00Z');
  assert.deepEqual(Object.keys(merged.stages), ['build', 'plant', 'challenge', 'while', 'score']);
  assert.equal(merged.stages.score.challenge.found, 10, 'the stage run again replaces its own record');
  assert.equal(merged.stages.build.sessions[0].turns, 67);
  assert.deepEqual(merged.checks, now.checks, "the checks are this run's");
  assert.deepEqual(merged.runs, [{ at: '2026-12-10T21:10:00Z', stages: ['score'], dry: false, failedChecks: [] }]);
  // A second run adds its own entry.
  const again = mergeReport(merged, now, '2026-12-11T09:00:00Z');
  assert.equal(again.runs.length, 2);
});

test('a stage not run keeps its earlier record; a failed one replaces it; a dry run marks the report', () => {
  const earlier = { dry: false, stages: { challenge: { findings: 68 }, while: { findings: 69 } }, checks: [] };
  const now = {
    dry: true,
    stages: { challenge: 'not run: a check it needs failed', while: 'failed: Error: no built case', build: 'not run: a check it needs failed' },
    checks: [check('Claude Code installed', false)],
  };
  const merged = mergeReport(earlier, now, 'then');
  assert.deepEqual(merged.stages.challenge, { findings: 68 });
  assert.equal(merged.stages.while, 'failed: Error: no built case');
  assert.equal(merged.stages.build, 'not run: a check it needs failed', 'a stage never run is recorded as not run');
  assert.equal(merged.dry, true);
  assert.deepEqual(merged.runs[0].failedChecks, ['Claude Code installed']);
  // No report before, or one that is not an object: this run's alone.
  assert.deepEqual(mergeReport(null, { dry: false, stages: { score: {} }, checks: [] }, 'now').stages, { score: {} });
  assert.deepEqual(mergeReport([], { dry: false, stages: { score: {} }, checks: [] }, 'now').stages, { score: {} });
});

test("a lost report is made again from the stages' files, and the sessions summed", () => {
  const scored = (found, findings) => ({ planted: 10, found, missed: 10 - found, findings, kindRight: 9, others: { count: 1 }, defects: [], rest: [] });
  const stages = stagesFromFiles({
    build: { dry: false, case: {}, sessions: [session('builder', 67, 2.8798398, 698, 695_400)] },
    plant: { key: {}, plants: [{ id: 'D2' }, { id: 'D1' }], left: [] },
    challenge: { dry: false, session: session('challenger', 41, 6.8933258, 1320, 1_317_131) },
    while: { dry: false, sessions: [session('builder', 55, 2.0944503, 980, 978_600), session('round-1', 15, 2.2509145, 383)] },
    score: { challenge: scored(10, 68), while: undefined },
  });
  assert.deepEqual(Object.keys(stages), ['build', 'plant', 'challenge', 'while', 'score']);
  assert.equal(stages.build.dry, undefined, "the build stage's record is its summary without dry");
  assert.deepEqual(stages.plant, { planted: ['D2', 'D1'], left: [] });
  assert.deepEqual(stages.score, { challenge: { planted: 10, found: 10, missed: 0, findings: 68, others: { count: 1 } } });
  const paid = sessions(stages);
  assert.deepEqual(
    paid.list.map((one) => [one.label, one.turns, one.cost, one.minutes]),
    [
      ['builder', 67, 2.88, 11.6],
      ['challenger', 41, 6.89, 22],
      ['builder', 55, 2.09, 16.3],
      // No result line: the wall clock.
      ['round-1', 15, 2.25, 6.4],
    ],
  );
  // Summed before rounding: 14.12, not 14.11.
  assert.equal(paid.cost, 14.12);
  assert.equal(paid.turns, 178);
  assert.deepEqual(stagesFromFiles({}), {});
});
