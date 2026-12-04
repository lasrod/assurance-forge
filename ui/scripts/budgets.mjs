// The responsiveness budgets (RS1 of docs/roadmap/responsiveness.md) and the
// browser's timings set beside them (P2). `pnpm verify` writes the table
// into its report; the nightly run's budget row runs this on verify's report
// and fails when a budget is over or was not measured:
//
//   node ui/scripts/budgets.mjs <verify's report folder> [--out <budgets.md>]
//
// Exits 0 when every budget checked is within, 1 when one is over or a case
// was not measured, 2 when the report holds no timings.
//
// Every number is the median of the runs e2e/capture/timing.spec.ts made
// (three), so one slow run on a machine in use does not fail a budget. No
// margin is added to a budget: the plan's numbers are checked as written.

import { existsSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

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
export function check(timing) {
  const rows = [];
  if (!timing?.cases) return rows;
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
      rows.push({ case: name, nodes: result.nodes, key, measure: budget.what, value: shown, budget: limitShown, status, runs, detail });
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

/** What the rows come to: counts, and the rows over or not measured, by name. */
export function summary(rows) {
  const over = rows.filter((row) => row.status === 'over');
  const missing = rows.filter((row) => row.status === 'not measured');
  const within = rows.filter((row) => row.status === 'within');
  const name = (row) => `${row.case}: ${row.measure}${row.detail && row.key === 'menu' ? ` (${row.detail})` : ''} ${row.value} > ${row.budget}`;
  const parts = [`${within.length} within`, `${over.length} over`];
  if (missing.length) parts.push(`${missing.length} not measured`);
  let text = parts.join(', ');
  if (over.length) text += `; over: ${over.map(name).join('; ')}`;
  if (missing.length) text += `; not measured: ${missing.map((row) => `${row.case} (${row.detail ?? row.measure})`).join('; ')}`;
  return { ok: over.length === 0 && missing.length === 0, within: within.length, over: over.length, notMeasured: missing.length, text };
}

/** The rows as a Markdown table. */
export function markdown(rows) {
  const lines = ['| Case | Measure | Median | Budget | | Runs |', '|---|---|--:|--:|---|---|'];
  for (const row of rows) {
    const status = row.status === 'over' ? '**over**' : row.status;
    const measure = row.detail ? `${row.measure} (${row.detail})` : row.measure;
    const runs = row.runs?.length ? row.runs.map((value) => (typeof value === 'number' ? Math.round(value) : '–')).join(', ') : '';
    lines.push(`| ${row.case}${row.nodes ? ` (${row.nodes.toLocaleString('en')} nodes)` : ''} | ${measure} | ${row.value} | ${row.budget} | ${status} | ${runs} |`);
  }
  return lines;
}

// ===== The nightly run's budget row =====

// Run as a command, not imported: compared as URLs of the real path, and
// without case on Windows, so a checkout's casing or a junction to it cannot
// make the row skip its check and pass.
const invoked = (() => {
  if (!process.argv[1]) return false;
  try {
    const same = (a, b) => (process.platform === 'win32' ? a.toLowerCase() === b.toLowerCase() : a === b);
    return same(pathToFileURL(realpathSync(process.argv[1])).href, import.meta.url);
  } catch {
    return false;
  }
})();

if (invoked) {
  const args = process.argv.slice(2);
  const folder = args.find((arg, at) => !arg.startsWith('--') && args[at - 1] !== '--out');
  const out = args.includes('--out') ? args[args.indexOf('--out') + 1] : null;
  if (!folder) {
    console.error('usage: node ui/scripts/budgets.mjs <verify report folder> [--out <budgets.md>]');
    process.exit(2);
  }
  const reportPath = join(folder, 'report.json');
  const timing = existsSync(reportPath) ? JSON.parse(readFileSync(reportPath, 'utf8')).timing : null;
  if (!timing?.cases || !Object.keys(timing.cases).length) {
    console.log('budgets: no timings in the report: nothing was checked');
    process.exit(2);
  }
  const rows = check(timing);
  const result = summary(rows);
  if (out) writeFileSync(out, [`# Budgets ${result.ok ? 'within' : 'MISSED'}`, '', result.text, '', ...markdown(rows), ''].join('\n'));
  console.log(markdown(rows).join('\n'));
  console.log(`\nbudgets: ${result.text}`);
  process.exit(result.ok ? 0 : 1);
}
