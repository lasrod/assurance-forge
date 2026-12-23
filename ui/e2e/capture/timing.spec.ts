// Responsiveness in the browser (P2 of docs/roadmap/responsiveness.md): what
// the user waits for, timed in the page, on the samples and on the generated
// cases of 2,000 and 5,000 nodes that the native bench makes (`pnpm verify`
// makes them and names their folder in AF_CASES_DIR). Measured, not
// asserted: `pnpm verify` sets each number beside its budget (RS1) with
// scripts/budgets.mjs, and the nightly run fails its budget row on one over.
//
// Each measure is taken three times, and a budget is checked on the median,
// so one slow run on a machine in use does not fail it.
//
// A time runs from the input event the page received (its `timeStamp`) to
// the first animation frame that shows the answer, so the time Playwright
// takes to send the input is not in it. "Current after an edit" waits for
// the problem list, the evidence register (while the page reads it), the
// glossary and the term uses to be of the revision on screen
// (`window.__assuranceForgeReads`).

import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import { wait } from '../waits';
import { wholeCase } from '../wholeCase';
import { CASES as TIMED_CASES } from '../../scripts/budgets.mjs';

const OUT = resolve(process.env.AF_CAPTURE_DIR ?? 'verification/latest/screens');
const CASES = process.env.AF_CASES_DIR ? resolve(process.env.AF_CASES_DIR) : null;
mkdirSync(OUT, { recursive: true });
const RUNS = 3;

/** What each case is, and where its file is. */
interface Case {
  name: string;
  file: string | null;
  language: string;
  /** Edits, menus, selection and Save are timed on it, not only the open. */
  sequence: boolean;
}

const sample = (file: string) => resolve('..', 'testdata', 'sacm', file);
const generated = (stem: string) => (CASES ? resolve(CASES, `${stem}.sacm.xmi`) : null);

const CASE_LIST: Case[] = [
  { name: 'the core sample', file: sample('sacm_example_core_argument.sacm.xmi'), language: 'en', sequence: false },
  { name: 'oasc-ja', file: sample('oasc-ja.sacm.xmi'), language: 'ja', sequence: false },
  { name: 'the large case', file: sample('safety-case-sanitized-strict.sacm.xmi'), language: 'en', sequence: true },
  { name: '2,000 nodes', file: generated('2000-plain'), language: 'en', sequence: true },
  { name: '5,000 nodes', file: generated('5000-plain'), language: 'en', sequence: true },
];
// The budgets know the same cases, and fail the row for one not measured.
if (CASE_LIST.map((entry) => entry.name).join('|') !== TIMED_CASES.join('|')) {
  throw new Error('the timed cases differ from the cases ui/scripts/budgets.mjs expects (CASES)');
}

// No trace, and no `expect` on a locator: Playwright's trace takes a
// snapshot of the page after each action, and an `expect` not met at once
// an ARIA snapshot of it, both on the page's main thread. At 5,000 nodes
// each is a long task of its own, 0.3 to 0.5 s for the trace and 20 s for
// the ARIA snapshot of the panels' rows, which the clock would count as the
// page's (P5 of the plan). A menu that asks the core opens a moment after
// the click now that the core is in a worker, so the first look misses it.
test.use({ trace: 'off' });

// ===== In the page: the clock =====

type Until =
  | { kind: 'revision' }
  | { kind: 'reads' }
  | { kind: 'shown'; selector: string }
  | { kind: 'gone'; selector: string }
  | { kind: 'selected'; id: string }
  | { kind: 'hovered'; id: string };

interface Arm {
  /** The input events that start the clock: the first of them after arming. */
  on: string[];
  /** For a key, which one (KeyboardEvent.key, any case). */
  key?: string;
  /** What is waited for, by name. */
  until: Record<string, Until>;
}

interface Timed {
  /** Milliseconds from the input to the first frame showing each answer. */
  ms: Record<string, number>;
  /** Animation frames from the input to it. */
  frames: Record<string, number>;
  /** The longest task on the main thread meanwhile, in ms (0 when none was over 50 ms). */
  longestTaskMs: number;
}

/** Installed in the page before it loads: a frame counter, the input events, the long tasks. */
function clock() {
  type Armed = Arm & { start: number | null; startFrame: number; revision: number; ends: Record<string, number>; frames: Record<string, number> };
  let frame = 0;
  let armed: Armed | null = null;
  const tasks: { start: number; end: number }[] = [];
  const keep = (entries: PerformanceEntryList) => {
    for (const entry of entries) tasks.push({ start: entry.startTime, end: entry.startTime + entry.duration });
  };
  let observer: PerformanceObserver | null = null;
  try {
    observer = new PerformanceObserver((list) => keep(list.getEntries()));
    observer.observe({ type: 'longtask', buffered: true });
  } catch {
    // No long tasks in this browser: none are reported.
  }
  const visible = (selector: string) => {
    const element = document.querySelector<HTMLElement>(selector);
    return !!element && (element.offsetParent !== null || getComputedStyle(element).position === 'fixed');
  };
  const met = (until: Until, at: Armed) => {
    const state = window.__assuranceForge;
    switch (until.kind) {
      case 'revision':
        return (state?.revision ?? 0) > at.revision && (state?.drawn.nodes ?? 0) > 0;
      case 'reads': {
        const reads = window.__assuranceForgeReads;
        const revision = state?.revision ?? 0;
        if (!reads || revision <= at.revision || reads.problems !== revision) return false;
        // Each answered, of the revision on screen: none still waited for.
        // The Evidence register, while the page does not read it (RS11),
        // is null and waits for nothing.
        return (reads.evidence === null || reads.evidence === revision) && [reads.glossary, reads.termUses].every((read) => read === revision);
      }
      case 'shown':
        return visible(until.selector);
      case 'gone':
        return !visible(until.selector);
      case 'selected':
        return state?.selected === until.id;
      case 'hovered':
        return state?.hovered === until.id;
    }
  };
  const onInput = (event: Event) => {
    if (!armed || armed.start !== null || !armed.on.includes(event.type)) return;
    if (armed.key && (event as KeyboardEvent).key?.toLowerCase() !== armed.key.toLowerCase()) return;
    armed.start = event.timeStamp;
    armed.startFrame = frame;
    armed.revision = window.__assuranceForge?.revision ?? 0;
  };
  for (const type of ['pointermove', 'pointerup', 'click', 'contextmenu', 'keydown', 'change']) window.addEventListener(type, onInput, { capture: true });
  // The time the frame's callbacks run, after the work before it: the
  // frame's own timestamp is when it began, which can be before that work.
  const tick = () => {
    const now = performance.now();
    frame += 1;
    const at = armed;
    if (at && at.start !== null) {
      for (const [name, until] of Object.entries(at.until)) {
        if (at.ends[name] === undefined && met(until, at)) {
          at.ends[name] = now;
          at.frames[name] = frame - at.startFrame;
        }
      }
    }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
  (window as unknown as { __afClock: unknown }).__afClock = {
    arm(arm: Arm) {
      armed = { ...arm, start: null, startFrame: 0, revision: 0, ends: {}, frames: {} };
    },
    done() {
      return !!armed && armed.start !== null && Object.keys(armed.until).every((name) => armed!.ends[name] !== undefined);
    },
    result(): Timed {
      // Long tasks reported but not yet delivered to the observer.
      if (observer) keep(observer.takeRecords());
      const at = armed!;
      const start = at.start!;
      const end = Math.max(...Object.values(at.ends));
      const longest = Math.max(0, ...tasks.filter((task) => task.end > start && task.start < end).map((task) => task.end - task.start));
      const ms: Record<string, number> = {};
      for (const [name, value] of Object.entries(at.ends)) ms[name] = Math.round((value - start) * 10) / 10;
      return { ms, frames: { ...at.frames }, longestTaskMs: Math.round(longest) };
    },
  };
}

declare global {
  interface Window {
    __afClock: { arm(arm: Arm): void; done(): boolean; result(): Timed };
  }
}

/** Arms the clock, acts, and waits for every answer. */
async function timed(page: Page, arm: Arm, act: () => Promise<void>, timeout = 180_000): Promise<Timed> {
  await page.evaluate((value) => window.__afClock.arm(value), arm);
  await act();
  await expect.poll(() => page.evaluate(() => window.__afClock.done()), { timeout, intervals: [20, 50, 100, 250] }).toBe(true);
  return page.evaluate(() => window.__afClock.result());
}

// ===== The page =====

const canvas = (page: Page) => page.locator('canvas.af-canvas');

/**
 * One field of the test hook, read alone: the whole hook carries the
 * diagram, which takes seconds to read at 5,000 nodes, longer than a poll's
 * time to wait.
 */
async function field<K extends 'viewport' | 'selected'>(page: Page, key: K) {
  return page.evaluate((key) => window.__assuranceForge?.[key] ?? null, key);
}

async function hook(page: Page) {
  const state = await page.evaluate(() => window.__assuranceForge);
  if (!state?.viewport || !state.diagram) throw new Error('nothing drawn');
  return { viewport: state.viewport, diagram: state.diagram.diagram, selected: state.selected, revision: state.revision };
}

/** A node's centre on the page, and whether it is well inside the canvas. */
async function centre(page: Page, id: string) {
  const { viewport: view, diagram } = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const node = diagram.nodes.find((candidate) => candidate.id === id);
  if (!node) throw new Error(`no node ${id}`);
  const { x, y, width, height } = node.shape.rect;
  const at = { x: box.x + (x + width / 2) * view.scale + view.offsetX, y: box.y + (y + height / 2) * view.scale + view.offsetY };
  const within = (margin: number) => at.x > box.x + margin && at.x < box.x + box.width - margin && at.y > box.y + margin && at.y < box.y + box.height - margin;
  return { ...at, inside: within(60), visible: within(15), box };
}

/** The node brought into the canvas by panning with the wheel, as a user would. */
async function inView(page: Page, id: string) {
  for (let attempt = 0; attempt < 4; attempt += 1) {
    const at = await centre(page, id);
    if (at.inside) return at;
    const before = await field(page, 'viewport');
    await page.mouse.move(at.box.x + at.box.width / 2, at.box.y + at.box.height / 2);
    await page.mouse.wheel(at.x - (at.box.x + at.box.width / 2), at.y - (at.box.y + at.box.height / 2));
    // A view that cannot pan further does not change: tried again, then taken as it is.
    await expect
      .poll(() => field(page, 'viewport'))
      .not.toEqual(before)
      .catch(() => undefined);
  }
  const at = await centre(page, id);
  if (!at.visible) throw new Error(`${id} could not be brought into view`);
  return at;
}

/** The middle of a relationship's last segment, the one into its child alone, on the page. */
async function onLine(page: Page, from: string, to: string) {
  const { viewport: view, diagram } = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const edge = diagram.edges.find((candidate) => candidate.from === from && candidate.to === to);
  if (!edge) throw new Error(`no line from ${from} to ${to}`);
  const [a, b] = edge.points.slice(-2);
  const x = box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX;
  const y = box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY;
  return { x, y, onCanvas: x > box.x + 15 && x < box.x + box.width - 15 && y > box.y + 15 && y < box.y + box.height - 15 };
}

/**
 * The nodes the sequence works on, at 100% in the middle of the case: a Goal
 * with a Solution or Goal under it (by a supportedBy line), a Solution, and
 * another node to point at.
 */
async function picks(page: Page) {
  const { viewport: view, diagram } = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const middle = { x: box.width / 2, y: box.height / 2 };
  const distance = (id: string) => {
    const { x, y, width, height } = diagram.nodes.find((node) => node.id === id)!.shape.rect;
    return Math.hypot((x + width / 2) * view.scale + view.offsetX - middle.x, (y + height / 2) * view.scale + view.offsetY - middle.y);
  };
  const kind = new Map(diagram.nodes.map((node) => [node.id, node.kind]));
  const lines = diagram.edges.filter((edge) => edge.kind === 'supportedBy' && kind.get(edge.from) === 'goal');
  const byDistance = (ids: string[]) => [...new Set(ids)].sort((a, b) => distance(a) - distance(b));
  const goal = byDistance(lines.map((edge) => edge.from))[0];
  const child = lines.find((edge) => edge.from === goal)?.to;
  const solution = byDistance(diagram.nodes.filter((node) => node.kind === 'solution').map((node) => node.id))[0];
  const other = byDistance(diagram.nodes.map((node) => node.id).filter((id) => id !== goal && id !== solution))[0];
  if (!goal || !child || !solution || !other) throw new Error('no Goal with a node under it, or no Solution');
  return { goal, child, solution, other };
}

/**
 * The view's paint interval over about a second of wheel events, panned or
 * zoomed with Ctrl; and the display's own interval, from the frames of half
 * a second with no input before them (during the wheel events a slow paint
 * slows the frames too, so they would not tell it).
 */
async function paintInterval(page: Page, zoom: boolean) {
  // Each run from the case at fit, so no run starts where the last left the view.
  const fit = await fitView(page);
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  return page.evaluate(
    ({ zoom, x, y }) =>
      new Promise<{ meanMs: number | null; worstMs: number | null; displayMs: number; paints: number }>((done) => {
        const stamps: number[] = [];
        const idle: number[] = [];
        let lastPaints = -1;
        let step = 0;
        let start = 0;
        const element = document.querySelector('canvas.af-canvas')!;
        const median = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] ?? 0;
        const still = (now: number) => {
          idle.push(now);
          if (now - idle[0] < 500) requestAnimationFrame(still);
          else {
            start = performance.now();
            requestAnimationFrame(tick);
          }
        };
        const tick = (now: number) => {
          step += 1;
          // Panned, or zoomed, one way and back by turns of 15 frames: the
          // view stays within about 180 px of fit, the diagram on screen
          // (what is off it is not drawn, and would make the paint cheap).
          const sign = Math.floor(step / 15) % 2 === 0 ? 1 : -1;
          element.dispatchEvent(
            new WheelEvent('wheel', { deltaX: zoom ? 0 : 12 * sign, deltaY: zoom ? -8 * sign : 6 * sign, ctrlKey: zoom, bubbles: true, cancelable: true, clientX: x, clientY: y }),
          );
          const paints = window.__assuranceForge?.paints ?? 0;
          if (paints !== lastPaints) stamps.push(now);
          lastPaints = paints;
          if (now - start < 1000) requestAnimationFrame(tick);
          else {
            const gaps = stamps.slice(1).map((at, i) => at - stamps[i]);
            const displayGaps = idle.slice(1).map((at, i) => at - idle[i]);
            const mean = (xs: number[]) => xs.reduce((a, b) => a + b, 0) / Math.max(1, xs.length);
            // Fewer than two paints: the view did not move, and nothing was measured.
            const painted = gaps.length > 0;
            done({
              meanMs: painted ? Math.round(mean(gaps) * 10) / 10 : null,
              worstMs: painted ? Math.round(Math.max(...gaps) * 10) / 10 : null,
              displayMs: Math.round(median(displayGaps) * 10) / 10,
              paints: stamps.length,
            });
          }
        };
        requestAnimationFrame(still);
      }),
    { zoom, x: box.x + box.width / 2, y: box.y + box.height / 2 },
  ).then((measured) => ({ ...measured, fitScale: fit.scale }));
}

/** The case fitted to the canvas (Shift+1), once the view has settled there. */
async function fitView(page: Page) {
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Shift+Digit1');
  const viewport = async () => JSON.stringify(await field(page, 'viewport'));
  let last = '';
  await expect
    .poll(
      async () => {
        const now = await viewport();
        const settled = now === last && now !== 'null';
        last = now;
        return settled;
      },
      { timeout: 30_000 },
    )
    .toBe(true);
  return (await field(page, 'viewport'))!;
}

// ===== What is written =====

const TIMING = resolve(OUT, 'timing.json');

/**
 * Each case's timings, written as each case ends, so one that fails keeps
 * the others'. The file starts with every case not measured, once per run
 * (timing-setup.ts, the capture config's global setup), not here: a worker
 * started again after a failure would erase the cases timed before it. Read
 * as it is, with nothing checked first, and written whole: to a file beside
 * it, then renamed over it.
 */
function record(name: string, value: unknown) {
  let all: { runs: number; cases: Record<string, unknown> };
  try {
    all = JSON.parse(readFileSync(TIMING, 'utf8'));
  } catch (error) {
    // Missing: begun afresh. Unreadable or broken: failed, rather than
    // written again without the other cases' timings.
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    all = { runs: RUNS, cases: {} };
  }
  all.cases[name] = value;
  const next = `${TIMING}.${process.pid}.tmp`;
  writeFileSync(next, `${JSON.stringify(all, null, 2)}\n`);
  renameSync(next, TIMING);
}

for (const entry of CASE_LIST) {
  test(`timing ${entry.name}`, async ({ page }) => {
    test.setTimeout(20 * 60_000);
    if (!entry.file || !existsSync(entry.file)) {
      record(entry.name, { notMeasured: entry.file ? `no file at ${entry.file}` : 'no generated cases (AF_CASES_DIR)' });
      test.skip(true, `${entry.name}: no file`);
      return;
    }
    const file = entry.file;
    // Until the case's timings are all taken: a test that fails or runs out of time leaves this.
    record(entry.name, { notMeasured: 'its timing test did not finish' });
    await page.addInitScript(clock);
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(`/?lang=${entry.language}&theme=light`);
    await expect(page.getByTestId('open-file')).toBeAttached();
    const result: Record<string, unknown> = { file: file.split(/[\\/]/).pop() };

    // Open: the file chosen with the page started, to its first paint, and
    // to its problem list and registers.
    const open: Timed[] = [];
    for (let run = 0; run < RUNS; run += 1) {
      open.push(
        await timed(page, { on: ['change'], until: { firstPaint: { kind: 'revision' }, current: { kind: 'reads' } } }, () =>
          page.getByTestId('open-file').setInputFiles(file),
        ),
      );
    }
    // A case of several modules opens on them (#1304): what follows is timed on the whole case, as before.
    await wholeCase(page, { ifModules: true, timeout: wait(120_000) });
    const drawn = await hook(page);
    result.nodes = drawn.diagram.nodes.length;
    result.edges = drawn.diagram.edges.length;
    result.open = { firstPaintMs: open.map((run) => run.ms.firstPaint), currentMs: open.map((run) => run.ms.current), longestTaskMs: open.map((run) => run.longestTaskMs) };

    // Panning and zooming, at fit.
    const pan = [];
    const zoom = [];
    for (let run = 0; run < RUNS; run += 1) pan.push(await paintInterval(page, false));
    for (let run = 0; run < RUNS; run += 1) zoom.push(await paintInterval(page, true));
    result.pan = pan;
    result.zoom = zoom;
    if (!entry.sequence) {
      record(entry.name, result);
      return;
    }

    // The sequence, at 100% in the middle of the case: Shift+1 fits, Shift+0 is 100% about the middle.
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('Shift+Digit1');
    await page.keyboard.press('Shift+Digit0');
    await expect.poll(async () => (await field(page, 'viewport'))?.scale, { timeout: 30_000 }).toBe(1);
    const { goal, child, solution, other } = await picks(page);
    result.picks = { goal, child, solution, other };
    const hover: Timed[] = [];
    const select: Timed[] = [];
    const menus: Record<string, Timed[]> = { 'node menu': [], 'Move…': [], 'Connect…': [], 'line menu': [] };
    const edits: Record<string, Timed[]> = { add: [], remove: [], 'remove a branch': [], undo: [], redo: [], 'text set': [] };
    const save: Timed[] = [];
    const edit = { diagram: { kind: 'revision' }, current: { kind: 'reads' } } as const;
    const menu = page.getByRole('menu');
    const banner = page.locator('.af-move-banner');

    for (let run = 0; run < RUNS; run += 1) {
      // Hover, then a selection.
      const pointed = await inView(page, other);
      await page.mouse.move(pointed.x - 200, pointed.y - 200);
      hover.push(await timed(page, { on: ['pointermove'], until: { shown: { kind: 'hovered', id: other } } }, () => page.mouse.move(pointed.x, pointed.y)));
      // Nothing selected first, so the click's selection is a change to show.
      await page.locator('.af-canvas-host').focus();
      await page.keyboard.press('Escape');
      await expect.poll(() => field(page, 'selected'), { timeout: 30_000 }).toBeNull();
      let at = await inView(page, goal);
      select.push(await timed(page, { on: ['pointerup'], until: { shown: { kind: 'selected', id: goal } } }, () => page.mouse.click(at.x, at.y)));

      // The node's menu (the add menu), and an add from it.
      menus['node menu'].push(await timed(page, { on: ['contextmenu'], until: { shown: { kind: 'shown', selector: '[role="menu"]' } } }, () => page.mouse.click(at.x, at.y, { button: 'right' })));
      edits.add.push(await timed(page, { on: ['click'], until: edit }, () => menu.getByRole('menuitem', { name: 'Add Solution' }).click()));
      const added = await field(page, 'selected');
      if (!added || added === goal) throw new Error('the Solution added is not selected');
      // Removed with Delete (a leaf), then Undo and Redo of that.
      await page.locator('.af-canvas-host').focus();
      edits.remove.push(await timed(page, { on: ['keydown'], key: 'Delete', until: edit }, () => page.keyboard.press('Delete')));
      edits.undo.push(await timed(page, { on: ['keydown'], key: 'z', until: edit }, () => page.keyboard.press('ControlOrMeta+z')));
      // Ctrl+Shift+Z, or Shift+Cmd+Z on macOS: redo on every platform (ui/src/shell/shortcuts.ts).
      edits.redo.push(await timed(page, { on: ['keydown'], key: 'z', until: edit }, () => page.keyboard.press('ControlOrMeta+Shift+z')));

      // A text set: the Goal's name, from Element Properties.
      at = await inView(page, goal);
      await page.mouse.click(at.x, at.y);
      await expect.poll(() => field(page, 'selected'), { timeout: 30_000 }).toBe(goal);
      const name = page.getByTestId('element-name');
      await name.fill(`Timed name, run ${run + 1}`);
      edits['text set'].push(await timed(page, { on: ['keydown'], key: 'Enter', until: edit }, () => name.press('Enter')));

      // The menus that ask the core: Move…, Connect… of a Solution, a line's menu; and Remove of the Goal, an edit at once (R4).
      at = await inView(page, goal);
      await page.mouse.click(at.x, at.y, { button: 'right' });
      await menu.waitFor({ timeout: 30_000 });
      menus['Move…'].push(await timed(page, { on: ['click'], until: { shown: { kind: 'shown', selector: '.af-move-banner' } } }, () => menu.getByRole('menuitem', { name: 'Move…' }).click()));
      await banner.getByRole('button', { name: /^Cancel/ }).click();
      await banner.waitFor({ state: 'hidden', timeout: 30_000 });
      const evidence = await inView(page, solution);
      await page.mouse.click(evidence.x, evidence.y, { button: 'right' });
      await menu.waitFor({ timeout: 30_000 });
      menus['Connect…'].push(
        await timed(page, { on: ['click'], until: { shown: { kind: 'shown', selector: '.af-move-banner' } } }, () =>
          menu.getByRole('menuitem', { name: 'Connect to another parent…' }).click(),
        ),
      );
      await banner.getByRole('button', { name: /^Cancel/ }).click();
      await banner.waitFor({ state: 'hidden', timeout: 30_000 });
      at = await inView(page, goal);
      await page.mouse.click(at.x, at.y, { button: 'right' });
      await menu.waitFor({ timeout: 30_000 });
      edits['remove a branch'].push(await timed(page, { on: ['click'], until: edit }, () => menu.getByRole('menuitem', { name: 'Remove', exact: true }).click()));
      // Taken back, not timed: the Goal and what is under it are needed again.
      await page.locator('.af-canvas-host').focus();
      await timed(page, { on: ['keydown'], key: 'z', until: edit }, () => page.keyboard.press('ControlOrMeta+z'));
      // The line into the child, on the canvas: the child brought into view if it is not.
      await inView(page, goal);
      let line = await onLine(page, goal, child);
      if (!line.onCanvas) {
        await inView(page, child);
        line = await onLine(page, goal, child);
      }
      if (!line.onCanvas) throw new Error(`the line from ${goal} to ${child} could not be brought into view`);
      menus['line menu'].push(await timed(page, { on: ['contextmenu'], until: { shown: { kind: 'shown', selector: '[role="menu"]' } } }, () => page.mouse.click(line.x, line.y, { button: 'right' })));
      // The line's own menu, not the canvas's: the click was on the line.
      await page.getByRole('menu', { name: 'Line' }).waitFor({ timeout: 30_000 });
      await page.keyboard.press('Escape');
      await menu.waitFor({ state: 'hidden', timeout: 30_000 });

      // Save: in the browser a download; done when the case is no longer marked as changed.
      await page.locator('.af-canvas-host').focus();
      save.push(await timed(page, { on: ['keydown'], key: 's', until: { saved: { kind: 'gone', selector: '[data-testid="modified"]' } } }, () => page.keyboard.press('ControlOrMeta+s')));
    }
    const of = (list: Timed[], key: string) => list.map((run) => run.ms[key]);
    result.hover = { frames: hover.map((run) => run.frames.shown), ms: of(hover, 'shown') };
    result.select = { frames: select.map((run) => run.frames.shown), ms: of(select, 'shown') };
    result.menus = Object.fromEntries(Object.entries(menus).map(([key, list]) => [key, of(list, 'shown')]));
    result.edits = Object.fromEntries(
      Object.entries(edits).map(([key, list]) => [key, { diagramMs: of(list, 'diagram'), currentMs: of(list, 'current'), longestTaskMs: list.map((run) => run.longestTaskMs) }]),
    );
    result.save = { ms: of(save, 'saved'), longestTaskMs: save.map((run) => run.longestTaskMs) };
    record(entry.name, result);
  });
}
