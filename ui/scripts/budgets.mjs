// The responsiveness budgets (RS1 of docs/roadmap/responsiveness.md) and the
// browser's timings set beside them (P2). `pnpm verify` writes the table
// into its report; the nightly run's budget row runs this on verify's report:
//
//   node ui/scripts/budgets.mjs <verify's report folder> [--out <budgets.md>]
//                               [--baseline <file>] [--record]
//
// The row fails on a regression only (the user's decisions, 4 December 2026):
// a figure within its budget that goes over by more than the allowance (one
// frame for hover and selection, 10% for a time); a known over, one named in
// the baseline (budgets-baseline.json, beside this file), that is worse than
// its baseline figure by more than the baseline's margin; or a case not
// measured. A figure over by no more than the allowance is shown as "over,
// within the allowance", and a known over within its margin as known:
// neither fails. A known over that comes within its budget is named, and
// does not fail either: the baseline shrinks by hand, in the change with
// the fix that brought the figure within, not by the nightly run.
//
// Exits 0 when nothing regressed, 1 when something did or a case was not
// measured, 2 when the report holds no timings. --record writes the
// baseline from the report's overs instead of checking (exit 0).
//
// Every number is the median of the runs e2e/capture/timing.spec.ts made
// (three), so one slow run on a machine in use does not fail a budget. The
// budgets are the plan's, as written: the allowance only decides whether an
// over fails the row.

import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/**
 * The budgets in milliseconds (frames for hover and selection), by the size
 * of the case: `small` to 2,000 nodes, `large` at 5,000. The plan gives the
 * edit's median and the reads after it at 2,000 and 10,000 nodes: at 5,000
 * the 10,000's are checked, as a case half that size must meet them too; the
 * edit's worst it gives to 2,000 nodes only. `null`: no budget at that size.
 */
export const BUDGETS = {
  open: { what: 'Open to first paint', small: 1500, large: 3000 },
  panMean: { what: 'Panning: paint interval, mean', factor: 1.1 },
  panWorst: { what: 'Panning: worst frame', small: 50, large: 50 },
  zoomMean: { what: 'Zooming: paint interval, mean', factor: 1.1 },
  zoomWorst: { what: 'Zooming: worst frame', small: 50, large: 50 },
  hover: { what: 'Hover: frames to show it', small: 1, large: 1, unit: 'frames' },
  select: { what: 'Selection: frames to show it', small: 1, large: 1, unit: 'frames' },
  menu: { what: 'A menu that asks the core', small: 100, large: 100 },
  editMedian: { what: 'An edit to its diagram on screen: median of all', small: 100, large: 300 },
  editWorst: { what: 'An edit to its diagram on screen: worst', small: 300, large: null },
  current: { what: 'The problem list and registers current after an edit: worst', small: 1000, large: 3000 },
  save: { what: 'Save', small: 1000, large: 1000 },
  longTask: { what: 'The longest task on the main thread during the edits', small: 50, large: 50, from: 'P5' },
};

/** The cases e2e/capture/timing.spec.ts times: one missing from a report was not measured. */
export const CASES = ['the core sample', 'oasc-ja', 'the large case', '2,000 nodes', '5,000 nodes'];

/**
 * How far a figure within its budget may go over before the row fails: one
 * frame for a measure counted in frames, a tenth of the budget for a time
 * (the user's decision, 4 December 2026).
 */
export const ALLOWANCE = { frames: 1, time: 0.1 };

/** The largest case a size budget applies to: "to 2,000 nodes" and "at 5,000". */
const SMALL = 2000;
const LARGE = 5000;
/** Room for the generator's count of nodes against the size it was asked for. */
const ROUND = 1.05;

export const median = (values) => {
  const sorted = values.filter((value) => typeof value === 'number' && Number.isFinite(value)).sort((a, b) => a - b);
  if (!sorted.length) return null;
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
};

/** The committed baseline of known overs. */
export const BASELINE = join(dirname(fileURLToPath(import.meta.url)), 'budgets-baseline.json');

/** How a row is named in the baseline: its case, its measure and, for a menu, which. */
const known = (row) => `${row.case} / ${row.key}${row.key === 'menu' ? ` / ${row.detail}` : ''}`;

/** The baseline file read, or an empty one when there is none. */
export function readBaseline(file = BASELINE) {
  if (!existsSync(file)) return { margin: 0, known: [] };
  return JSON.parse(readFileSync(file, 'utf8'));
}

/** A baseline of the rows over now, for --record. */
export function baselineOf(rows, { margin, commit, recorded }) {
  return {
    recorded,
    commit,
    margin,
    known: rows
      .filter((row) => row.status === 'over')
      .map((row) => ({ case: row.case, measure: row.key, ...(row.key === 'menu' ? { menu: row.detail } : {}), value: Math.round(row.number * 10) / 10, budget: row.limit })),
  };
}

const size = (nodes) => (nodes <= SMALL * ROUND ? 'small' : nodes <= LARGE * ROUND ? 'large' : null);

function ms(value, unit = 'ms') {
  if (value === null || value === undefined) return '–';
  if (unit === 'frames') return `${value} frame${value === 1 ? '' : 's'}`;
  if (value >= 1000) return `${(value / 1000).toFixed(value >= 10000 ? 1 : 2)} s`;
  return `${Math.round(value)} ms`;
}

/**
 * The budget rows of the browser's timings: for each case and measure, the
 * median, its budget, and whether it is within. A measure whose budget waits
 * for a later goal (`from`) is shown, not checked.
 */
export function check(timing, baseline = { margin: 0, known: [] }) {
  const rows = [];
  if (!timing?.cases) return rows;
  const knownOvers = new Map(baseline.known.map((entry) => [`${entry.case} / ${entry.measure}${entry.measure === 'menu' ? ` / ${entry.menu}` : ''}`, entry]));
  for (const name of CASES) {
    if (!(name in timing.cases)) rows.push({ case: name, measure: 'Every measure', value: '–', budget: '–', status: 'not measured', detail: 'not in the timings' });
  }
  for (const [name, result] of Object.entries(timing.cases)) {
    if (result.notMeasured) {
      rows.push({ case: name, measure: 'Every measure', value: '–', budget: '–', status: 'not measured', detail: result.notMeasured });
      continue;
    }
    const tier = size(result.nodes);
    const row = (key, value, { runs, detail, unit } = {}) => {
      const budget = BUDGETS[key];
      const limit = budget.factor !== undefined ? null : tier ? budget[tier] : null;
      const shownUnit = unit ?? budget.unit ?? 'ms';
      let status;
      if (value === null) status = 'not measured';
      else if (budget.from) status = `not checked until ${budget.from}`;
      else if (budget.factor !== undefined) status = value.median === null ? 'not measured' : value.limit === null ? 'no budget' : value.median <= value.limit ? 'within' : 'over';
      else if (limit === null || limit === undefined) status = 'no budget';
      else status = value <= limit ? 'within' : 'over';
      const shown = budget.factor !== undefined ? ms(value?.median) : ms(value, shownUnit);
      const limitShown =
        budget.factor !== undefined
          ? value?.limit !== null && value?.limit !== undefined
            ? `${ms(value.limit)} (the display interval, ${value.display} ms, +${Math.round((budget.factor - 1) * 100)}%)`
            : '–'
          : limit === null || limit === undefined
            ? '–'
            : ms(limit, shownUnit);
      const number = budget.factor !== undefined ? (value?.median ?? null) : value;
      const limitNumber = budget.factor !== undefined ? (value?.limit ?? null) : (limit ?? null);
      const entry = { case: name, nodes: result.nodes, key, measure: budget.what, value: shown, budget: limitShown, status, runs, detail, number, limit: limitNumber, unit: shownUnit };
      const base = knownOvers.get(known(entry));
      if (!base && status === 'over') {
        const slack = shownUnit === 'frames' ? limitNumber + ALLOWANCE.frames : limitNumber * (1 + ALLOWANCE.time);
        entry.allowance = Math.round(slack * 10) / 10;
        entry.allowanceShown = ms(entry.allowance, shownUnit);
        if (number <= slack) entry.status = 'allowed';
      }
      if (base) {
        entry.baseline = base.value;
        entry.baselineShown = ms(base.value, shownUnit);
        const allowed = base.value * (1 + baseline.margin);
        if (status === 'within') entry.status = 'now within';
        else if (status === 'over') entry.status = number > allowed ? 'worse' : 'known over';
      }
      rows.push(entry);
    };
    row('open', median(result.open?.firstPaintMs ?? []), { runs: result.open?.firstPaintMs });
    for (const [kind, list] of [
      ['pan', result.pan],
      ['zoom', result.zoom],
    ]) {
      if (!list?.length) continue;
      const display = median(list.map((run) => run.displayMs));
      const mean = median(list.map((run) => run.meanMs));
      row(`${kind}Mean`, { median: mean, display, limit: display === null ? null : Math.round(display * BUDGETS[`${kind}Mean`].factor * 10) / 10 }, { runs: list.map((run) => run.meanMs) });
      row(`${kind}Worst`, median(list.map((run) => run.worstMs)), { runs: list.map((run) => run.worstMs) });
    }
    // Opened and panned only: no edits, menus or selection were timed on it.
    if (!result.edits) continue;
    row('hover', median(result.hover.frames), { runs: result.hover.frames, detail: `${ms(median(result.hover.ms))} from the pointer's move` });
    row('select', median(result.select.frames), { runs: result.select.frames, detail: `${ms(median(result.select.ms))} from the click` });
    for (const [menu, runs] of Object.entries(result.menus)) row('menu', median(runs), { runs, detail: menu });
    const edits = Object.entries(result.edits);
    const all = edits.flatMap(([, edit]) => edit.diagramMs);
    row('editMedian', median(all), { runs: all, detail: edits.map(([name]) => name).join(', ') });
    const worst = edits.map(([name, edit]) => [name, median(edit.diagramMs)]).filter(([, value]) => value !== null).sort((a, b) => b[1] - a[1])[0];
    row('editWorst', worst?.[1] ?? null, { detail: worst ? `${worst[0]}, the slowest edit's median` : undefined });
    const current = edits.map(([name, edit]) => [name, median(edit.currentMs)]).filter(([, value]) => value !== null).sort((a, b) => b[1] - a[1])[0];
    row('current', current?.[1] ?? null, { detail: current ? `${current[0]}, the slowest edit's median` : undefined });
    row('save', median(result.save.ms), { runs: result.save.ms });
    const tasks = edits.map(([name, edit]) => [name, median(edit.longestTaskMs)]).filter(([, value]) => value !== null).sort((a, b) => b[1] - a[1])[0];
    row('longTask', tasks?.[1] ?? null, { detail: tasks ? `${tasks[0]}, the median of its runs` : undefined });
  }
  return rows;
}

/**
 * What the rows come to: counts, and by name the regressions (over newly,
 * worse than the baseline, not measured) and the known overs come within.
 * `ok` is false on a regression only.
 */
export function summary(rows, baseline = { margin: 0, known: [] }) {
  const of = (status) => rows.filter((row) => row.status === status);
  const over = of('over');
  const worse = of('worse');
  const missing = of('not measured');
  const knownOver = of('known over');
  const allowed = of('allowed');
  const nowWithin = of('now within');
  const within = of('within');
  const label = (row) => `${row.case}: ${row.measure}${row.detail && row.key === 'menu' ? ` (${row.detail})` : ''}`;
  // Exact, as an over near its allowance would round to the same figure.
  const exact = (row, value) => (row.unit === 'frames' ? ms(value, 'frames') : `${Math.round(value * 10) / 10} ms`);
  const parts = [`${within.length + nowWithin.length} within`, `${over.length} over newly`, `${worse.length} worse than the baseline`, `${knownOver.length} known over`, `${allowed.length} over within the allowance`];
  if (missing.length) parts.push(`${missing.length} not measured`);
  let text = parts.join(', ');
  if (over.length) text += `; over newly: ${over.map((row) => (row.allowance === undefined ? `${label(row)} ${row.value} > ${row.budget}` : `${label(row)} ${exact(row, row.number)} > ${exact(row, row.limit)}, past the allowance ${exact(row, row.allowance)}`)).join('; ')}`;
  if (worse.length) text += `; worse than the baseline by more than ${Math.round(baseline.margin * 100)}%: ${worse.map((row) => `${label(row)} ${row.value}, baseline ${row.baselineShown}`).join('; ')}`;
  if (allowed.length) text += `; over within the allowance: ${allowed.map((row) => `${label(row)} ${exact(row, row.number)} > ${exact(row, row.limit)}, allowance ${exact(row, row.allowance)}`).join('; ')}`;
  if (missing.length) text += `; not measured: ${missing.map((row) => `${row.case} (${row.detail ?? row.measure})`).join('; ')}`;
  if (nowWithin.length) text += `; known overs within tonight (remove one from the baseline when a fix brought it within, not for one quiet night): ${nowWithin.map(label).join('; ')}`;
  // A baseline entry that matches no row: renamed, or its case not measured.
  // (A case not measured is named once already, above.)
  const named = new Set(rows.map(known));
  const unmeasured = new Set(missing.map((row) => row.case));
  const stale = baseline.known.filter((entry) => !unmeasured.has(entry.case) && !named.has(`${entry.case} / ${entry.measure}${entry.measure === 'menu' ? ` / ${entry.menu}` : ''}`));
  if (stale.length) text += `; in the baseline but not in the timings: ${stale.map((entry) => `${entry.case} / ${entry.measure}${entry.menu ? ` / ${entry.menu}` : ''}`).join('; ')}`;
  const ok = over.length === 0 && worse.length === 0 && missing.length === 0;
  return { ok, within: within.length + nowWithin.length, over: over.length, worse: worse.length, known: knownOver.length, allowed: allowed.length, notMeasured: missing.length, nowWithin: nowWithin.length, text };
}

/** The rows as a Markdown table. */
export function markdown(rows) {
  const lines = ['| Case | Measure | Median | Budget | | Runs |', '|---|---|--:|--:|---|---|'];
  const shown = {
    over: (row) => `**over** (newly, past the allowance ${row.allowanceShown})`,
    allowed: (row) => `over, within the allowance (${row.allowanceShown})`,
    worse: (row) => `**over, worse** than its baseline ${row.baselineShown}`,
    'known over': (row) => `over (known, baseline ${row.baselineShown})`,
    'now within': 'within (a known over: remove it from the baseline if a fix brought it here)',
  };
  for (const row of rows) {
    const label = shown[row.status];
    const status = typeof label === 'function' ? label(row) : (label ?? row.status);
    const measure = row.detail ? `${row.measure} (${row.detail})` : row.measure;
    const runs = row.runs?.length ? row.runs.map((value) => (typeof value === 'number' ? Math.round(value) : '–')).join(', ') : '';
    lines.push(`| ${row.case}${row.nodes ? ` (${row.nodes.toLocaleString('en')} nodes)` : ''} | ${measure} | ${row.value} | ${row.budget} | ${status} | ${runs} |`);
  }
  return lines;
}

// ===== The nightly run's budget row =====

// Run as a command, not imported (by verify.mjs, the timing spec and its
// setup): known by the script's name alone, so no casing, junction or drive
// of the checkout can make the row skip its check and pass.
const invoked = /^budgets\.mjs$/i.test(basename(process.argv[1] ?? ''));

if (invoked) {
  const args = process.argv.slice(2);
  const valueOf = (flag) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : null);
  const folder = args.find((arg, at) => !arg.startsWith('--') && !['--out', '--baseline'].includes(args[at - 1]));
  const out = valueOf('--out');
  const baselineFile = valueOf('--baseline') ?? BASELINE;
  if (!folder) {
    console.error('usage: node ui/scripts/budgets.mjs <verify report folder> [--out <budgets.md>] [--baseline <file>] [--record]');
    process.exit(2);
  }
  const reportPath = join(folder, 'report.json');
  const timing = existsSync(reportPath) ? JSON.parse(readFileSync(reportPath, 'utf8')).timing : null;
  if (!timing?.cases || !Object.keys(timing.cases).length) {
    console.log('budgets: no timings in the report: nothing was checked');
    process.exit(2);
  }
  const report = JSON.parse(readFileSync(reportPath, 'utf8'));
  if (args.includes('--record')) {
    const old = readBaseline(baselineFile);
    const rows = check(timing);
    const next = baselineOf(rows, { margin: old.margin || 0.5, commit: report.environment?.assuranceForge?.commit ?? null, recorded: new Date().toISOString().slice(0, 10) });
    writeFileSync(baselineFile, `${JSON.stringify(old.about ? { about: old.about, ...next } : next, null, 2)}\n`);
    console.log(`budgets: recorded ${next.known.length} known overs in ${baselineFile}`);
    process.exit(0);
  }
  const baseline = readBaseline(baselineFile);
  const rows = check(timing, baseline);
  const result = summary(rows, baseline);
  if (out) writeFileSync(out, [`# Budgets ${result.ok ? 'kept' : 'REGRESSED'}`, '', result.text, '', ...markdown(rows), ''].join('\n'));
  console.log(markdown(rows).join('\n'));
  console.log(`\nbudgets: ${result.text}`);
  process.exit(result.ok ? 0 : 1);
}
