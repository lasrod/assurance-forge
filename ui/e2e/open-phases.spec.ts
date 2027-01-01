// An open's phases, its progress and its Cancel (P7 of the responsiveness
// plan, decisions RS7 to RS9). In a build that holds the core's worker for
// a while in each phase of an open (`slowOpen`), as a large case's phases
// hold it: after 300 ms the open shows its phase, "Reading the file",
// "Checking the case", "Laying out the diagram", the bar counting them; from
// 2 s, Cancel, which stops the worker: nothing is open after it, and the
// next open opens in a new core. The diagram comes first, the problem list
// after it (`slowChecks` holds its read), the status bar's counts with it.

import { expect, test, type Page } from '@playwright/test';
import { wait } from './waits';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';
const LARGE = 'safety-case-sanitized-strict.sacm.xmi';
// Each phase of an open holds the core this long; each derived read, CHECK.
const PHASE = 1200;
const CHECK = 1500;

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge ?? null);

/** What the open says in one phase: in the middle of the canvas, and its bar's value there and in the status bar. */
interface PhaseSaid {
  phase: string;
  card: string;
  step: string | null;
  inline: string | null;
}

declare global {
  interface Window {
    __openSeen?: string[];
    __openSeenAt?: Record<string, number>;
    __openSaid?: PhaseSaid[];
    __cancelTook?: { asked?: number; shown?: number };
  }
}

/**
 * Records, in the order they first show, each phase the open shows, its
 * Cancel, the diagram drawn and the problem counts; and when each first
 * showed, after the file was chosen (`start`). And what each phase says,
 * which a busy machine's test looks for too late, the phase over (#1238).
 */
async function watch(page: Page) {
  await page.evaluate(() => {
    const seen: string[] = [];
    const at: Record<string, number> = {};
    window.__openSeen = seen;
    window.__openSeenAt = at;
    const said: PhaseSaid[] = [];
    window.__openSaid = said;
    window.addEventListener('change', () => (at.start ??= performance.now()), { capture: true });
    const add = (what: string) => {
      if (seen.includes(what)) return;
      seen.push(what);
      at[what] = performance.now();
    };
    const look = () => {
      const shown = document.querySelector('[data-testid="opening-card"]') ?? document.querySelector('[data-testid="opening"]');
      if (shown) add(`phase:${shown.getAttribute('data-phase')}`);
      const card = document.querySelector('[data-testid="opening-card"]');
      const inline = document.querySelector('[data-testid="opening"]');
      const phase = card?.getAttribute('data-phase');
      const value = (of: Element | null) => of?.querySelector('[role="progressbar"]')?.getAttribute('aria-valuetext') ?? null;
      if (card && phase) {
        const now = { phase, card: card.textContent ?? '', step: value(card), inline: value(inline) };
        if (!said.some((each) => JSON.stringify(each) === JSON.stringify(now))) said.push(now);
      }
      if (document.querySelector('[data-testid="opening-cancel"], [data-testid="opening-card-cancel"]')) add('cancel');
      if (window.__assuranceForge?.revision) add('drawn');
      if (/\d/.test(document.querySelector('[data-testid="problem-counts"]')?.textContent ?? '')) add('counts');
      requestAnimationFrame(look);
    };
    look();
  });
}

const seen = (page: Page) => page.evaluate(() => window.__openSeen ?? []);

/** That the open said `words` in `phase`, with its `step` in the card and `inline` in the status bar, whenever it showed. */
async function expectSaid(page: Page, phase: string, words: string, step: string, inline: string) {
  await expect
    .poll(() => page.evaluate(() => window.__openSaid ?? []), { timeout: wait(4 * PHASE) })
    .toContainEqual({ phase, card: expect.stringContaining(words), step, inline });
}

/** The page with nothing open, its welcome shown. */
async function welcome(page: Page, query: string) {
  await page.goto(`/?${query}`);
  await expect(page.getByTestId('welcome')).toBeVisible();
}

const open = (page: Page, file: string) => page.getByTestId('open-file').setInputFiles(`../testdata/sacm/${file}`);

test('an open shows its phases in order, then the diagram, then the problem list and its counts', async ({ page }) => {
  await welcome(page, `slowOpen=${PHASE}&slowChecks=${CHECK}`);
  await watch(page);
  await open(page, SAMPLE);
  // Nothing is shown yet: the open is in the middle of the canvas, and in the status bar.
  const card = page.getByTestId('opening-card');
  await expect(card).toContainText(`Opening ${SAMPLE}…`);
  await expect(page.getByTestId('open-announced')).toHaveText(`Opening ${SAMPLE}…`);
  await expectSaid(page, 'AF-OPEN-001', 'Reading the file', 'Step 1 of 3', 'Reading the file, step 1 of 3');
  await expectSaid(page, 'AF-OPEN-002', 'Checking the case', 'Step 2 of 3', 'Checking the case, step 2 of 3');
  await expectSaid(page, 'AF-OPEN-003', 'Laying out the diagram', 'Step 3 of 3', 'Laying out the diagram, step 3 of 3');

  // The diagram, and the problem list only after it: its read holds the core for CHECK.
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(3 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  expect(await page.evaluate(() => window.__assuranceForgeReads?.problems ?? null)).toBeNull();
  await expect(page.getByTestId('status')).toHaveText('8 nodes, 7 edges');
  await expect(page.getByTestId('opening')).toHaveCount(0);
  // How it ended is the status line's, a polite region of its own: not said twice.
  await expect(page.getByTestId('open-announced')).toHaveText('');
  await expect(page.getByTestId('status').locator('xpath=ancestor::*[@role="status"][1]')).toHaveText('8 nodes, 7 edges');
  // The counts wait for the list, said to be checked meanwhile.
  await expect(page.getByTestId('problem-counts')).toHaveText('Checking…');
  await expect(page.getByTestId('problem-counts')).toHaveText('1 error, 1 warning', { timeout: wait(3 * CHECK) });

  const order = await seen(page);
  expect(order.filter((what) => what.startsWith('phase:'))).toEqual(['phase:AF-OPEN-001', 'phase:AF-OPEN-002', 'phase:AF-OPEN-003']);
  // Cancel from 2 s: after the first phase, which ends at 1.2 s.
  expect(order.indexOf('cancel')).toBeGreaterThan(order.indexOf('phase:AF-OPEN-002'));
  expect(order.indexOf('drawn')).toBeGreaterThan(order.indexOf('phase:AF-OPEN-003'));
  expect(order.indexOf('counts')).toBeGreaterThan(order.indexOf('drawn'));
});

test('a fast open shows nothing of its progress', async ({ page }) => {
  await welcome(page, '');
  await watch(page);
  await open(page, SAMPLE);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await expect(page.getByTestId('problem-counts')).toHaveText('1 error, 1 warning');
  // Nothing of the open shows within 300 ms of the file chosen; a machine
  // slow enough to take longer may show it after.
  const at = await page.evaluate(() => window.__openSeenAt ?? {});
  for (const what of await seen(page)) {
    if (what !== 'drawn' && what !== 'counts') expect(at[what] - at.start, what).toBeGreaterThanOrEqual(300);
  }
  if (at.drawn - at.start < 300) expect(await seen(page)).toEqual(['drawn', 'counts']);
});

test('Cancel stops the worker: nothing is open after it, said so, and the next open opens', async ({ page }) => {
  // A case open first: opening another gives it up (RS8).
  await page.goto(`/?sample=${SAMPLE}&slowOpen=${PHASE}`);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(6 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  await open(page, LARGE);
  // A case is shown: the open is in the status bar alone, its Cancel there.
  const progress = page.getByTestId('opening');
  await expect(progress).toContainText(`Opening ${LARGE}…`);
  await expect(page.getByTestId('opening-card')).toHaveCount(0);
  const cancel = progress.getByRole('button', { name: 'Cancel' });
  await expect(cancel).toBeVisible({ timeout: wait(3 * PHASE) });
  // How long from the click to the welcome, measured on the page.
  await page.evaluate(() => {
    const took: { asked?: number; shown?: number } = {};
    window.__cancelTook = took;
    document.addEventListener('click', () => (took.asked ??= performance.now()), { capture: true });
    const look = () => {
      if (took.asked !== undefined && document.querySelector('[data-testid="welcome"]')) took.shown = performance.now();
      else requestAnimationFrame(look);
    };
    look();
  });
  await cancel.click();
  // At once, not at the open's end: the worker was stopped.
  await expect(page.getByTestId('welcome')).toBeVisible();
  const took = await page.evaluate(() => window.__cancelTook);
  expect((took?.shown ?? Infinity) - (took?.asked ?? 0)).toBeLessThan(PHASE);
  await expect(page.getByTestId('status')).toHaveText(`Opening ${LARGE} was cancelled`);
  await expect(page.getByTestId('welcome').getByRole('button', { name: 'Open a file…' })).toBeFocused();
  await expect(page.getByTestId('open-announced')).toHaveText('');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 0, edges: 0 });
  await expect(page.getByTestId('opening')).toHaveCount(0);

  // A new core took the stopped one's place, with nothing open.
  await open(page, SAMPLE);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(6 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  await expect(page.getByTestId('status')).toHaveText('8 nodes, 7 edges');
  await expect(page.getByTestId('problem-counts')).toHaveText('1 error, 1 warning');
});

test('Cancel while the page still reads the file stops the open there: nothing is opened after', async ({ page }) => {
  // The sample's bytes held on their way, as a slow network holds them.
  let release = () => undefined as void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(`**/samples/${SAMPLE}`, async (route) => {
    await held;
    await route.continue();
  });
  await page.goto(`/?sample=${SAMPLE}`);
  const card = page.getByTestId('opening-card');
  await expect(card).toContainText(`Opening ${SAMPLE}…`);
  await card.getByRole('button', { name: 'Cancel' }).click({ timeout: wait(3 * PHASE) });
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByTestId('status')).toHaveText(`Opening ${SAMPLE} was cancelled`);
  // The bytes arrive after: they are not opened.
  release();
  await page.waitForResponse(`**/samples/${SAMPLE}`);
  await page.waitForTimeout(500);
  await expect(page.getByTestId('welcome')).toBeVisible();
  expect((await hook(page))?.drawn ?? { nodes: 0, edges: 0 }).toEqual({ nodes: 0, edges: 0 });
  await expect(page.getByTestId('status')).toHaveText(`Opening ${SAMPLE} was cancelled`);
  await expect(page.getByTestId('welcome').getByRole('button', { name: 'Open a file…' })).toBeFocused();
});

test('cancelling an example by keyboard returns focus to Explore an example', async ({ page }) => {
  let release = () => undefined as void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route('**/assets/*.xmi', async (route) => {
    await held;
    await route.continue();
  });
  await welcome(page, '');
  const example = page.getByRole('button', { name: 'Explore an example' });
  await expect(example).toBeEnabled();
  await example.press('Enter');
  const cancel = page.getByTestId('opening-card').getByRole('button', { name: 'Cancel' });
  try {
    await expect(cancel).toBeVisible({ timeout: wait(3 * PHASE) });
    await cancel.press('Enter');
    await expect(example).toBeFocused();
  } finally {
    release();
  }
});

test('a case closed while another opens leaves the welcome, not the other open’s progress', async ({ page }) => {
  await page.goto(`/?sample=${SAMPLE}&slowOpen=${PHASE}`);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(6 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  await open(page, LARGE);
  await expect(page.getByTestId('opening')).toContainText(`Opening ${LARGE}…`);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  await expect(page.getByTestId('welcome')).toBeVisible();
  // The given-up open's later phases come, and its answer: none shows.
  await page.waitForTimeout(3 * PHASE);
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByTestId('opening')).toHaveCount(0);
  await expect(page.getByTestId('opening-card')).toHaveCount(0);
});

test('a file chosen while another opens shows its own phases alone, not the other’s', async ({ page }) => {
  await welcome(page, `slowOpen=${PHASE}`);
  await open(page, LARGE);
  const card = page.getByTestId('opening-card');
  await expect(card).toContainText(`Opening ${LARGE}…`);
  // The phases the card shows, each time it changes.
  await page.evaluate(() => {
    const shown: string[] = [];
    window.__openSeen = shown;
    const look = () => {
      const phase = document.querySelector('[data-testid="opening-card"]')?.getAttribute('data-phase');
      if (phase && shown[shown.length - 1] !== phase) shown.push(phase);
      requestAnimationFrame(look);
    };
    look();
  });
  // The second file waits behind the first, whose later phases come meanwhile.
  await open(page, SAMPLE);
  await expect(card).toContainText(`Opening ${SAMPLE}…`);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(8 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  const shown = await seen(page);
  // Its own three, in order, from the first: none of the first file's.
  expect(shown.slice(shown.lastIndexOf('AF-OPEN-001'))).toEqual(['AF-OPEN-001', 'AF-OPEN-002', 'AF-OPEN-003']);
  expect(shown.indexOf('AF-OPEN-002')).toBe(shown.lastIndexOf('AF-OPEN-002'));
});

test('in Japanese: the phases, the step, Cancel and what it says', async ({ page }) => {
  await welcome(page, `lang=ja&slowOpen=${PHASE}`);
  await watch(page);
  await open(page, SAMPLE);
  const card = page.getByTestId('opening-card');
  await expect(card).toContainText(`${SAMPLE} を開いています…`);
  // Both before Cancel is clicked: it is offered 2 s after the open starts,
  // which a worker late with the first phase can be still in.
  await expectSaid(page, 'AF-OPEN-001', 'ファイルを読み込んでいます', 'ステップ 1/3', 'ファイルを読み込んでいます（ステップ 1/3）');
  await expectSaid(page, 'AF-OPEN-002', 'ケースを確認しています', 'ステップ 2/3', 'ケースを確認しています（ステップ 2/3）');
  const cancel = card.getByRole('button', { name: 'キャンセル' });
  await expect(cancel).toBeVisible({ timeout: wait(3 * PHASE) });
  await cancel.click();
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByTestId('status')).toHaveText(`${SAMPLE} を開くのを取り消しました`);
  await expect(page.getByTestId('welcome').getByRole('button', { name: 'ファイルを開く…' })).toBeFocused();
  // The layout's phase, in another open, recorded anew.
  await page.evaluate(() => void (window.__openSaid!.length = 0));
  await open(page, SAMPLE);
  await expectSaid(page, 'AF-OPEN-003', '図をレイアウトしています', 'ステップ 3/3', '図をレイアウトしています（ステップ 3/3）');
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(3 * PHASE) }).toEqual({ nodes: 8, edges: 7 });
  await expect(page.getByTestId('status')).toHaveText('ノード 8 個、エッジ 7 本');
});
