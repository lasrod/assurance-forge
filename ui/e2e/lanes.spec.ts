// The two lanes and an answer being checked (P6 of the responsiveness plan,
// decisions RS5 (b) and RS10 (b)). In a build that holds the core's worker
// for a while in every derived read (`slowChecks`), as a long check holds
// the core: the user's next edit waits for the one read already sent, not
// for all of them; reads of an older revision are dropped unsent; and while
// the problem list is made again it is kept, quieter and said to be "Checking…",
// its repairs unavailable, as the status bar's counts say "Checking…".

import { expect, test, type Page } from '@playwright/test';
import { exactly, testTime, wait } from './waits';

// Each derived read holds the core this long.
const SLOW = 1000;
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const rows = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
const counts = (page: Page) => page.getByTestId('problem-counts');
/** "Checking…" over the panel shown. */
const note = (page: Page) => page.getByTestId('checking-note').filter({ visible: true });

/** The calls sent to the core since the log was last emptied, in order: `lane:method`. */
const sent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).map((call) => `${call.lane}:${call.method}`));

/** Every read the page shows is of the revision on screen. */
async function settled(page: Page, at: number) {
  await expect
    .poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: wait(20 * SLOW) })
    .toMatchObject({ problems: at, evidence: null, glossary: at, termUses: at });
  await expect(counts(page)).toHaveText(/\d+ errors?, \d+ warnings?/);
}

/** The core sample, slowed, with its problems shown and the stale undeveloped mark's problem chosen: cl_sub_2 is selected. */
async function opened(page: Page) {
  await page.goto(`/?sample=${SAMPLE}&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await settled(page, 1);
  await counts(page).click();
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
}

/** Keep each requested problem check pending until the action being tested.
 * Preserve the real worker's FIFO order and its slow read. Otherwise on
 * a busy runner it can finish before Playwright has even pressed a key. */
async function holdChecks(page: Page, count = 1) {
  const release = await page.evaluateHandle(() => {
    const send = Worker.prototype.postMessage;
    const queue: (() => void)[] = [];
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const call = args[0] as { method?: string } | null;
      if (!queue.length && call?.method !== 'problems') return Reflect.apply(send, this, args);
      queue.push(() => Reflect.apply(send, this, args));
    } as typeof send;
    return (last: boolean) => {
      if (last) Worker.prototype.postMessage = send;
      const batch = queue.splice(0);
      for (const post of batch) post();
      return batch.length;
    };
  });
  return async () => {
    const last = --count === 0;
    expect(await release.evaluate((resume, last) => resume(last), last)).toBeGreaterThan(0);
    if (last) await release.dispose();
  };
}

/** Sets cl_sub_2's name, from Element Properties. */
async function rename(page: Page, name: string) {
  const field = page.getByTestId('element-name');
  await field.fill(name);
  await field.press('Enter');
}

test('an edit waits only for the check already sent, and the checks of the revision it replaces are dropped unsent', async ({ page }) => {
  await opened(page);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  const release = await holdChecks(page, 2);
  await rename(page, 'First name');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => sent(page)).toContain('second:problems');
  await rename(page, 'Second name');
  // Both edits must reach the first lane even with the worker held.
  // Time the real queue once released, excluding the artificial hold.
  await expect.poll(async () => (await sent(page)).filter((call) => call === 'first:setText')).toHaveLength(2);
  const asked = Date.now();
  await release();
  // Looked at closely: the moment revision 3 is on screen.
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW), intervals: [20] }).toBe(3);
  const answered = Date.now() - asked;
  // Answered while the checks are still being made: the problem list shown
  // is an older revision's, and the counts say so once it has taken 300 ms.
  expect(await page.evaluate(() => window.__assuranceForgeReads?.problems)).toBeLessThan(3);
  await expect(counts(page)).toHaveText('Checking…');

  const calls = await sent(page);
  const edits = calls.flatMap((call, index) => (call === 'first:setText' ? [index] : []));
  expect(edits).toHaveLength(2);
  const between = calls.slice(edits[0], edits[1]).filter((call) => call.startsWith('second:'));
  // Revision 2's problem list was on its way; nothing derived was sent after it.
  expect(between).toEqual(['second:problems']);
  // Behind one check, not five.
  expect(answered).toBeLessThan(3 * SLOW);

  await release();
  await settled(page, 3);
  // Revision 2's other checks were never sent: each derived read after the
  // second edit is revision 3's, once.
  const after = (await sent(page)).slice(edits[1]).filter((call) => call.startsWith('second:'));
  expect([...after].sort()).toEqual(['second:glossary', 'second:problems', 'second:proposing', 'second:review', 'second:termUses']);
});

test('a problem list being made again is kept, quieter and said to be Checking…, and its repair waits for the list of the revision on screen', async ({ page }) => {
  await opened(page);
  const repair = page.getByTestId('problem-repair').getByRole('button');
  await expect(repair).toBeEnabled();
  await expect(note(page)).toHaveCount(0);

  const release = await holdChecks(page);
  await rename(page, 'A new name');
  await expect.poll(() => revision(page)).toBe(2);
  // The list of revision 1 stays, its row chosen, marked as being checked.
  await expect(counts(page)).toHaveText('Checking…');
  await expect(note(page)).toHaveText('Checking…');
  await expect(page.getByRole('listbox', { name: 'Problems' })).toHaveClass(/af-checking/);
  await expect(rows(page).filter({ hasText: 'AF-GSN-010' })).toHaveAttribute('aria-selected', 'true');
  // Its repair is of revision 1: unavailable, saying why, and a click does nothing.
  await expect(repair).toHaveAttribute('aria-disabled', 'true');
  await expect(repair).toHaveAccessibleDescription('Checking…');
  await repair.click({ force: true });
  await page.waitForTimeout(200);
  expect(await revision(page)).toBe(2);

  await release();
  // The list of revision 2 comes: current, nothing marked.
  await expect(counts(page)).toHaveText(/\d+ errors?, \d+ warnings?/, { timeout: wait(20 * SLOW) });
  await expect(note(page)).toHaveCount(0);
  await expect(page.getByRole('listbox', { name: 'Problems' })).not.toHaveClass(/af-checking/);
  // Chosen again from it, the repair is made.
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  await expect(repair).not.toHaveAttribute('aria-disabled', 'true');
  await repair.click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(rows(page).filter({ hasText: 'AF-GSN-010' })).toHaveCount(0, { timeout: wait(20 * SLOW) });
});

test('a check that is quick says nothing: no Checking…, nothing quieter', async ({ page }) => {
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(() => revision(page)).toBe(1);
  await counts(page).click();
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  // Watched from before the edit until its list comes.
  await page.evaluate(() => {
    const seen: string[] = [];
    (window as unknown as { seenChecking: string[] }).seenChecking = seen;
    new MutationObserver(() => {
      if (document.querySelector('[data-testid="checking-note"], .af-checking')) seen.push('checking');
      if (document.querySelector('[data-testid="problem-counts"]')?.textContent === 'Checking…') seen.push('counts');
    }).observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
  });
  await rename(page, 'A new name');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.problems ?? null)).toBe(2);
  expect(await page.evaluate(() => (window as unknown as { seenChecking: string[] }).seenChecking)).toEqual([]);
});

test('a text set and taken back before the answer that held it was read shows the text taken back', async ({ page }) => {
  await page.goto(`/?sample=terms.sacm.xmi&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await settled(page, 1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).click();
  const source = page.getByTestId('glossary-source');
  await expect(source).toHaveValue('ISO 34503:2023');
  await source.fill('ISO 21448');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Taken back at once: the glossary of revision 2, which holds the text
  // set, is dropped unsent behind revision 2's problem list.
  await source.blur();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(3);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.glossary ?? null), { timeout: wait(20 * SLOW) }).toBe(3);
  await expect(source).toHaveValue('ISO 34503:2023');
  const sent = await page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'glossary').length);
  // Read at the open and at revision 3 only.
  expect(sent).toBe(2);
});

test('a text set and typed back before the answer that held it was read is applied', async ({ page }) => {
  await page.goto(`/?sample=terms.sacm.xmi&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await settled(page, 1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).click();
  const source = page.getByTestId('glossary-source');
  await source.fill('ISO 21448');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // The glossary still shows the text before: typed back, it is a change.
  await source.fill('ISO 34503:2023');
  await source.press('Enter');
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(3);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.glossary ?? null), { timeout: wait(20 * SLOW) }).toBe(3);
  await expect(source).toHaveValue('ISO 34503:2023');
});

/** The terms sample, slowed, its glossary shown and Operational design domain chosen. */
async function glossaryOpened(page: Page, query = '') {
  await page.goto(`/?sample=terms.sacm.xmi&slowChecks=${SLOW}${query}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await settled(page, 1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).click();
}

/** Waits until the glossary shown is of revision `at`. */
const glossaryAt = (page: Page, at: number) =>
  expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.glossary ?? null), { timeout: wait(20 * SLOW) }).toBe(at);

test('a text applied and then written again after another is sent is applied: the last written wins', async ({ page }) => {
  // Each text's answer comes late too, so the next is sent while it is on its way.
  await glossaryOpened(page, '&slowTexts=600');
  const source = page.getByTestId('glossary-source');
  await source.fill('B source');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // The glossary still shows the text before; another is sent, and while it
  // is on its way the one applied is written again.
  await source.fill('C source');
  await source.press('Enter');
  await source.fill('B source');
  await source.press('Enter');
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(4);
  await glossaryAt(page, 4);
  await expect(source).toHaveValue('B source');
});

test('Escape over a text applied that no answer shows yet puts back the text applied, and leaving the field then sends nothing', async ({ page }) => {
  await glossaryOpened(page);
  const source = page.getByTestId('glossary-source');
  await source.fill('B source');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Typed over while the glossary still shows the text before, and cancelled.
  await source.fill('Typed');
  await source.press('Escape');
  // Read at once: the glossary of revision 2, when it comes, shows it too.
  expect(await source.inputValue()).toBe('B source');
  await source.focus();
  await source.blur();
  await glossaryAt(page, 2);
  expect(await revision(page)).toBe(2);
  await expect(source).toHaveValue('B source');
});

test('a single line refused over a text applied that no answer shows yet stays, Escape puts back the text applied, and leaving the field then sends nothing', async ({ page }) => {
  await glossaryOpened(page);
  const text = page.getByTestId('glossary-text');
  await text.fill('ODD2');
  await text.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Written as another term is: refused, while the glossary still shows ODD.
  await text.fill('hazard');
  await text.press('Enter');
  await expect(text).toHaveAttribute('aria-invalid', 'true');
  expect(await text.inputValue()).toBe('hazard');
  await text.press('Escape');
  // Read at once: the glossary of revision 2, when it comes, shows it too.
  expect(await text.inputValue()).toBe('ODD2');
  await text.blur();
  await glossaryAt(page, 2);
  expect(await revision(page)).toBe(2);
  await expect(text).toHaveValue('ODD2');
});

test('a review changed is checked from the moment it changes, and choosing a finding while it is goes back to the case', async ({ page }) => {
  // Slower here: the review is said to be checked long before the problem
  // list that brings its new revision is read.
  const slow = 2 * SLOW;
  test.setTimeout(testTime(60 * slow));
  const review = page.getByTestId('review-panel');
  const reviewNote = review.getByTestId('checking-note');
  const options = review.getByRole('listbox', { name: 'Review' }).getByRole('option');
  const banner = page.getByTestId('proposal-banner');
  const select = async (name: RegExp, id: string) => {
    await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name }).first().click();
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
  };
  const file = async (guideline: RegExp, problem: string) => {
    await page.getByTestId('element-review-file').click();
    await page.getByRole('dialog').getByRole('radio', { name: guideline }).check({ force: true });
    await page.getByTestId('finding-problem').fill(problem);
    await page.getByTestId('finding-file').click();
    await expect(page.getByRole('dialog')).toHaveCount(0);
  };
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&slowChecks=${slow}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * slow) }).toBe(1);
  await expect(counts(page)).toHaveText(/\d+ errors?, \d+ warnings?/, { timeout: wait(20 * slow) });
  await page.getByRole('tab', { name: /^Review/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^Review/ })).filter({ visible: true }).first().click();
  await expect(review).toBeVisible();
  await select(/ G3( ?[,、]|$)/, 'G3');
  await expect(reviewNote).toHaveCount(0, { timeout: wait(20 * slow) });

  // A finding filed: the review shown is the one before it, checked at once.
  await file(/^CL[.]1 /, 'Vague.');
  await expect(reviewNote).toBeVisible({ timeout: exactly(0.75 * slow) });
  await expect(reviewNote).toHaveCount(0, { timeout: wait(20 * slow) });
  await select(/ G2( ?[,、]|$)/, 'G2');
  await file(/^CL[.]2 /, 'Two claims in one.');
  await expect(reviewNote).toHaveCount(0, { timeout: wait(20 * slow) });

  // A proposal answering F1, previewed, and edited: its review is checked again.
  await options.filter({ hasText: 'F1 ·' }).click();
  await review.getByTestId('review-propose').click();
  await expect(banner).toContainText('Previewing P1', { timeout: wait(20 * slow) });
  await expect(reviewNote).toHaveCount(0, { timeout: wait(20 * slow) });
  const before = (await revision(page))!;
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 50 ms.');
  await page.getByTestId('element-statement').press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page), { timeout: wait(20 * slow) }).toBeGreaterThan(before);
  await expect(reviewNote).toBeVisible({ timeout: wait(20 * slow) });
  // Another finding chosen: nothing is previewed, but the case is shown
  // again, once the reads already sent let the proposal be closed.
  await options.filter({ hasText: 'F2 ·' }).click();
  await expect(banner).toHaveCount(0, { timeout: wait(20 * slow) });
});
