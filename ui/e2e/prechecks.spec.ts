// SCCG's pre-checks (milestone 3, step 5, G4; SG6, SG7): their candidates
// listed as information in a Guidelines source of the Problems panel, by the
// check's id and its guideline, and in Element Properties for the node
// selected, each guideline opening in the Guidelines tab.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });
const row = (page: Page, text: string | RegExp, name?: string) => list(page, name).getByRole('option').filter({ hasText: text });
const toggle = (page: Page, name: string) => page.getByRole('toolbar', { name: 'Problem filters' }).getByRole('button', { name: new RegExp(`^${name} \\d+$`) });

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

test('the candidates are information in a Guidelines source, by check and guideline', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').getByRole('button').click();
  await expect(toggle(page, 'Guidelines')).toHaveText(/5$/);
  await expect(row(page, 'Goal G2 is supported directly by a sub-claim')).toContainText('check-explicit-strategy · AR.2');
  await expect(row(page, 'Goal G3 has no evidence below it')).toContainText('check-evidence-trace · EV.1');
  await expect(row(page, 'Solution Sn2 cites an artifact without a section')).toContainText('EV.4');
  await expect(row(page, 'Solution Sn2 gives no owner, version, status, date or location')).toContainText('EV.7');
  await expect(row(page, 'Solution Sn3 cites content that may change')).toContainText('EV.8');
  await expect(row(page, 'candidate for').first().getByRole('img', { name: 'Information' })).toBeVisible();
  // Information: the status bar's counts and the diagram's marks are not theirs.
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 0 warnings');
  // The source filters them.
  await toggle(page, 'Guidelines').click();
  await expect(row(page, 'candidate for')).toHaveCount(0);
});

test('choosing a candidate selects its node, says what it means, and opens its guideline', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').getByRole('button').click();
  await row(page, 'Goal G3 has no evidence below it').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  const note = page.getByTestId('problem-precheck');
  await expect(note).toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await note.getByRole('button', { name: 'Open EV.1 in Guidelines' }).click();
  await expect(page.getByTestId('guideline-detail').getByRole('heading', { level: 3 })).toContainText('EV.1');
  // Another kind of problem has no such note.
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await row(page, 'has no location').first().click();
  await expect(page.getByTestId('problem-precheck')).toHaveCount(0);
});

test('Element Properties lists the selected node’s candidates, each guideline opening in the Guidelines tab', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn2$/ }).click();
  const candidates = page.getByTestId('element-sccg-candidates');
  await expect(candidates.getByRole('listitem')).toHaveCount(2);
  // The catalogue's interpretation goes with them, as published, behind a (?) on the heading (EP19).
  await expect(candidates).not.toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await candidates.getByRole('button', { name: 'About the pre-check' }).click();
  const interpretation = await toggletipSaid(page.getByTestId('element-sccg-interpretation'));
  await expect(interpretation).toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await expect(interpretation.locator('[lang="en"]')).toHaveCount(1);
  await candidates.getByRole('button', { name: 'EV.7' }).click();
  await expect(page.getByTestId('guideline-detail').getByRole('heading', { level: 3 })).toContainText('EV.7');
  // A node with none has no such list.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1$/ }).click();
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Evidence');
  await expect(page.getByTestId('element-sccg-candidates')).toHaveCount(0);
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await page.getByTestId('problem-counts').getByRole('button').click();
  await expect(row(page, '（EV.1 の候補）', '問題')).toHaveCount(1);
  await expect(row(page, '（AR.2 の候補）', '問題')).toHaveCount(1);
});
