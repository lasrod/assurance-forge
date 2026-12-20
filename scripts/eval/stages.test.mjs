// node --test scripts/eval/stages.test.mjs
// The review eval's two stages (stages.mjs): which items stage 2 runs
// again, and, on synthetic runs, that looking twice keeps the error rate at
// or below the nominal one with the stricter final interval.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { FINAL_INTERVAL, settledItem, simulate, stageTwoPicks } from './stages.mjs';

const item = (id, baseline, candidate) => ({ id, baseline, candidate });

test('an item is settled only when every run on both sides gives the same value', () => {
  assert.equal(settledItem(item('a', [1, 1], [1, 1, 1])), true);
  assert.equal(settledItem(item('b', [0, 0], [0, 0, 0])), true);
  assert.equal(settledItem(item('c', [1, 1], [1, 0, 1])), false, 'runs that differ on one side');
  assert.equal(settledItem(item('d', [1, 1], [0, 0, 0])), false, 'two sides that differ');
  assert.equal(settledItem(item('e', [2, 2], [2, 3, 2])), false, 'a count');
});

test('stage 2 picks the unsettled items of each inconclusive measure, each once, and none unless stage 1 is inconclusive', () => {
  const measures = {
    M1: { verdict: 'inconclusive', items: [item('D1', [1, 1], [1, 0, 1]), item('D2', [1, 1], [1, 1, 1]), item('D3', [0, 1], [1, 1, 1])] },
    M3: { verdict: 'as good', items: [item('K1', [0, 1], [2, 0, 1])] },
    M4: { verdict: 'inconclusive', items: [item('D1', [1, 1], [0, 0, 1]), item('D4', [1, 1], [0, 1, 1])] },
  };
  assert.deepEqual(stageTwoPicks(measures, 'inconclusive'), ['D1', 'D3', 'D4'], 'K1 is of a decided measure; D2 agrees in every run');
  assert.deepEqual(stageTwoPicks(measures, 'worse'), [], 'worse is decided: no stage 2');
  assert.deepEqual(stageTwoPicks(measures, 'as good or better'), []);
  assert.equal(FINAL_INTERVAL, 0.95);
});

// The nominal rate: a 90 % two-sided interval puts 5 % in each tail, so a
// false "better" (A/A) or a false "as good" (a candidate worse by exactly
// the margin) should come out at most 5 % of the time. Small enough to run
// in CI; docs/testing/review-eval.md gives a larger run of the same.
const NOMINAL = 0.05;
const spread = (draw) => 0.2 + 0.75 * draw();
const mixed = (draw) => (draw() < 0.7 ? 0.97 : 0.3 + 0.6 * draw());
const counts = (draw) => 0.4 + 2.2 * draw();
const RULE = 'two stages, 90 % then 95 %';

test('A/A on synthetic runs: two stages never call "better" or "worse" more often than the nominal rate', () => {
  for (const config of [
    { rate: mixed, margin: 0.05, items: 46 },
    { rate: spread, margin: 0.05, items: 46, baselineRuns: 3, baselineReused: false },
    { rate: counts, kind: 'count', margin: 0.1, better: 'lower', relative: true, items: 25 },
  ]) {
    const result = simulate({ trials: 250, iterations: 500, seed: 1397, ...config });
    assert.ok(result.stageTwoShare > 0.3, 'stage 2 runs often enough to be tested');
    for (const verdict of ['better', 'worse']) assert.ok(result.rates[RULE][verdict] <= NOMINAL, `${verdict}: ${result.rates[RULE][verdict]}`);
  }
});

test('a candidate worse by the margin: two stages, the second at 95 %, call it "as good" no more often than the nominal rate', () => {
  for (const config of [
    { rate: mixed, margin: 0.05, shift: -0.05, items: 46 },
    { rate: spread, margin: 0.05, shift: -0.05, items: 46 },
    { rate: counts, kind: 'count', margin: 0.1, better: 'lower', relative: true, scale: 1.1, items: 25 },
  ]) {
    const result = simulate({ trials: 250, iterations: 500, seed: 1397, ...config });
    const passed = result.rates[RULE]['as good'] + result.rates[RULE].better;
    assert.ok(passed <= NOMINAL, `as good or better: ${passed}`);
  }
});
