// The challenge trial's report.json (ui/scripts/challenge-trial.mjs), with
// no I/O. Each run of the script runs some stages; the report holds the
// last record of every stage run into the out-dir, so that `score` run
// alone does not drop the records of the paid stages before it (as it did
// for run 1 of 10 December 2026).

/** Whether a stage's record says it was not run, which leaves an earlier record standing. */
const notRun = (record) => typeof record === 'string' && record.startsWith('not run');

/**
 * The report after a run of the script: `earlier`, the report in the out-dir
 * (or nothing), with `now`'s stages over its own, a stage not run now keeping
 * its earlier record; `now`'s checks; and each run's stages, time and failed
 * checks in `runs`. `dry` is true when any run into the out-dir was dry: its
 * records are not a paid run's.
 */
export function mergeReport(earlier, now, at) {
  const before = earlier && typeof earlier === 'object' && !Array.isArray(earlier) ? earlier : {};
  const stages = { ...(before.stages ?? {}) };
  for (const [name, record] of Object.entries(now.stages ?? {})) {
    if (notRun(record) && name in stages) continue;
    stages[name] = record;
  }
  const run = {
    at,
    stages: Object.keys(now.stages ?? {}),
    dry: Boolean(now.dry),
    failedChecks: (now.checks ?? []).filter((one) => !one.ok).map((one) => one.what),
  };
  return {
    ...before,
    ...now,
    dry: Boolean(before.dry) || Boolean(now.dry),
    stages,
    runs: [...(before.runs ?? []), run],
  };
}

/** A score stage's record from the score.json it wrote, as the stage returns it. */
const scoreRecord = (scored) => ({ planted: scored.planted, found: scored.found, missed: scored.missed, findings: scored.findings, others: scored.others });

/**
 * Each stage's record as the stage returned it, made again from the files
 * it wrote: `build`, `challenge` and `while` from their summary.json (the
 * build stage's record is its summary without `dry`), `plant` from
 * plant/planted.json, and `score` from each stage's score.json. A file not
 * given is a stage not run. For a report a run lost.
 */
export function stagesFromFiles({ build, plant, challenge, while: building, score = {} }) {
  const stages = {};
  if (build) {
    const { dry, ...record } = build;
    stages.build = record;
  }
  if (plant) stages.plant = { planted: plant.plants.map((one) => one.id), left: plant.left };
  if (challenge) stages.challenge = challenge;
  if (building) stages.while = building;
  const scored = Object.fromEntries(Object.entries(score).filter(([, value]) => value).map(([name, value]) => [name, scoreRecord(value)]));
  if (Object.keys(scored).length > 0) stages.score = scored;
  return stages;
}

/**
 * Each paid session's turns, cost and time, from the stages' records: the
 * builders, the challenger and each round, and their total. Cost is the
 * CLI's, notional on a subscription; time is the CLI's own (`duration_ms`
 * of its result lines), or the wall clock where it gave none.
 */
export function sessions(stages) {
  const list = [];
  for (const name of ['build', 'challenge', 'while']) {
    const record = stages[name];
    if (!record || typeof record !== 'object') continue;
    for (const session of [...(record.sessions ?? []), ...(record.session ? [record.session] : [])]) {
      if (session.dry) continue;
      const ms = (session.results ?? []).reduce((sum, one) => sum + (one.ms ?? 0), 0) || (session.seconds ?? 0) * 1000;
      list.push({ stage: name, label: session.label, turns: session.turns ?? 0, cost: session.cost ?? 0, minutes: ms / 60_000 });
    }
  }
  const total = (field) => list.reduce((sum, one) => sum + one[field], 0);
  const round = (value, places) => Math.round(value * 10 ** places) / 10 ** places;
  return {
    list: list.map((one) => ({ ...one, cost: round(one.cost, 2), minutes: round(one.minutes, 1) })),
    turns: total('turns'),
    cost: round(total('cost'), 2),
    minutes: round(total('minutes'), 1),
  };
}
