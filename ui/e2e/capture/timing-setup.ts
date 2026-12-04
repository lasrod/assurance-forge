// The capture run's global setup: once per run, before any worker starts,
// timing.json is written with every timed case not measured. Each case's
// test replaces its own entry only when it has its timings, so a case that
// fails, runs out of time or does not run stays not measured, and the
// nightly run's budget row fails on it (ui/scripts/budgets.mjs). Written
// here, not in the spec's beforeAll, which Playwright runs again in each
// worker it starts after a failure, and which would erase the cases before.

import { mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { CASES } from '../../scripts/budgets.mjs';

export default function timingSetup() {
  const out = resolve(process.env.AF_CAPTURE_DIR ?? 'verification/latest/screens');
  mkdirSync(out, { recursive: true });
  const file = resolve(out, 'timing.json');
  const cases = Object.fromEntries(CASES.map((name: string) => [name, { notMeasured: 'its timing test did not run' }]));
  const next = `${file}.${process.pid}.tmp`;
  writeFileSync(next, `${JSON.stringify({ runs: 3, cases }, null, 2)}\n`);
  renameSync(next, file);
}
