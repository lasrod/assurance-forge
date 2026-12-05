// The two lanes and an answer being checked (P6 of the responsiveness plan,
// decisions RS5 (b) and RS10 (b)). In a build that holds the core's worker
// for a while in every derived read (`slowChecks`), as a long check holds
// the core: the user's next edit waits for the one read already sent, not
// for all of them; reads of an older revision are dropped unsent; and while
// the problem list is made again it is kept, dimmed and headed "Checking…",
// its repairs unavailable, as the status bar's counts say "Checking…".

import { expect, test, type Page } from '@playwright/test';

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
    .poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: 20 * SLOW })
    .toEqual({ problems: at, evidence: null, glossary: at, termUses: at });
  await expect(counts(page)).toHaveText(/errors/);
}

/** The core sample, slowed, with its problems shown and the stale undeveloped mark's problem chosen: cl_sub_2 is selected. */
async function opened(page: Page) {
  await page.goto(`/?sample=${SAMPLE}&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await settled(page, 1);
  await counts(page).getByRole('button').click();
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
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
  await rename(page, 'First name');
  await expect.poll(() => revision(page)).toBe(2);
  // At once, while the checks of revision 2 are being made.
  const asked = Date.now();
  await rename(page, 'Second name');
  // Looked at closely: the moment revision 3 is on screen.
  await expect.poll(() => revision(page), { timeout: 20 * SLOW, intervals: [20] }).toBe(3);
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

  await settled(page, 3);
  // Revision 2's other checks were never sent: each derived read after the
  // second edit is revision 3's, once.
  const after = (await sent(page)).slice(edits[1]).filter((call) => call.startsWith('second:'));
  expect([...after].sort()).toEqual(['second:glossary', 'second:problems', 'second:proposing', 'second:review', 'second:termUses']);
});

test('a problem list being made again is kept, dimmed and headed Checking…, and its repair waits for the list of the revision on screen', async ({ page }) => {
  await opened(page);
  const repair = page.getByTestId('problem-repair').getByRole('button', { name: 'Repair' });
  await expect(repair).toBeEnabled();
  await expect(note(page)).toHaveCount(0);

  await rename(page, 'A new name');
  await expect.poll(() => revision(page)).toBe(2);
  // The list of revision 1 stays, its row chosen, marked as being checked.
  await expect(counts(page)).toHaveText('Checking…');
  await expect(note(page)).toHaveText('Checking…');
  await expect(page.getByRole('listbox', { name: 'Problems' })).toHaveClass(/af-checking/);
  await expect(rows(page).filter({ hasText: 'AF-GSN-010' })).toHaveAttribute('aria-selected', 'true');
  // Its repair is of revision 1: unavailable, and a click does nothing.
  await expect(repair).toHaveAttribute('aria-disabled', 'true');
  await repair.click({ force: true });
  await page.waitForTimeout(200);
  expect(await revision(page)).toBe(2);

  // The list of revision 2 comes: current, nothing marked.
  await expect(counts(page)).toHaveText(/errors/, { timeout: 20 * SLOW });
  await expect(note(page)).toHaveCount(0);
  await expect(page.getByRole('listbox', { name: 'Problems' })).not.toHaveClass(/af-checking/);
  // Chosen again from it, the repair is made.
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  await expect(repair).not.toHaveAttribute('aria-disabled', 'true');
  await repair.click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(rows(page).filter({ hasText: 'AF-GSN-010' })).toHaveCount(0, { timeout: 20 * SLOW });
});

test('a check that is quick says nothing: no Checking…, no dimming', async ({ page }) => {
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(() => revision(page)).toBe(1);
  await counts(page).getByRole('button').click();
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
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await settled(page, 1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Operational design domain/ }).click();
  const source = page.getByTestId('glossary-source');
  await expect(source).toHaveValue('ISO 34503:2023');
  await source.fill('ISO 21448');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Taken back at once: the glossary of revision 2, which holds the text
  // set, is dropped unsent behind revision 2's problem list.
  await source.blur();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(3);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.glossary ?? null), { timeout: 20 * SLOW }).toBe(3);
  await expect(source).toHaveValue('ISO 34503:2023');
  const sent = await page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'glossary').length);
  // Read at the open and at revision 3 only.
  expect(sent).toBe(2);
});

test('a text set and typed back before the answer that held it was read is applied', async ({ page }) => {
  await page.goto(`/?sample=terms.sacm.xmi&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await settled(page, 1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Operational design domain/ }).click();
  const source = page.getByTestId('glossary-source');
  await source.fill('ISO 21448');
  await source.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // The glossary still shows the text before: typed back, it is a change.
  await source.fill('ISO 34503:2023');
  await source.press('Enter');
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(3);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.glossary ?? null), { timeout: 20 * SLOW }).toBe(3);
  await expect(source).toHaveValue('ISO 34503:2023');
});
