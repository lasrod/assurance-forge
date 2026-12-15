// The problems of the registers and the glossary (milestone 3, step 4, G1;
// PL1 to PL3, PL10 to PL13): listed in the Problems panel, worded in either
// language; the Claims and evidence register's only while its tab is on,
// turning it on and off changing the list with no edit; and choosing one
// showing what it is about.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'problems-registers.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });
const rows = (page: Page, name?: string) => list(page, name).getByRole('option');
const row = (page: Page, text: string | RegExp, name?: string) => rows(page, name).filter({ hasText: text });

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(list(page, query.includes('lang=ja') ? '問題' : 'Problems')).toBeVisible();
}

/** View ▸ Claims and evidence, as the user turns it on and off. */
async function toggleCse(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Claims and evidence', exact: true }).click();
  await page.keyboard.press('Escape');
}

test('the evidence register and the glossary list their problems, a warning before information', async ({ page }) => {
  await opened(page);
  // Evidence for nothing, and one text of two terms: warnings.
  await expect(row(page, 'Solution Sn9 is evidence for nothing').getByRole('img', { name: 'Warning' })).toBeVisible();
  await expect(row(page, '2 terms have the text “ODD”').getByRole('img', { name: 'Warning' })).toBeVisible();
  // What is missing: information.
  await expect(row(page, 'Solution Sn2 has no location').getByRole('img', { name: 'Information' })).toBeVisible();
  await expect(row(page, 'The resource “Old report” is cited by nothing.')).toHaveCount(1);
  await expect(row(page, 'The term “Hazard analysis” has no definition.')).toHaveCount(1);
  for (const word of ['ECU', 'ISO', 'SOTIF']) await expect(row(page, `Goal G2 uses “${word}”`)).toHaveCount(1);
  await expect(row(page, 'AF-REG-001')).toContainText('AF-REG-001');
  // The status bar counts the warnings among the rest (P8).
  await expect(page.getByTestId('problem-counts')).toContainText('2 warnings');
  // The Claims and evidence register is off: none of its problems.
  await expect(row(page, 'AF-REG-004')).toHaveCount(0);
});

test('a problem quotes a case’s text in its language: an acronym in the statement’s, a term’s text in none, an untagged name as English (#1190, #1307)', async ({ page }) => {
  await opened(page);
  await expect(row(page, 'Goal G2 uses “SOTIF”').locator('span[lang="ja"]')).toHaveText('SOTIF');
  await expect(row(page, 'Goal G2 uses “ECU”').locator('span[lang="en"]')).toHaveText('ECU');
  await expect(row(page, '2 terms have the text “ODD”').locator('span[lang=""]')).toHaveText('ODD');
  const resource = row(page, 'The resource “Old report” is cited by nothing.');
  await expect(resource.locator('span[lang="en"]')).toHaveText('Old report');
  // Its repair's status quotes it so too.
  await resource.click();
  await page.getByTestId('problem-repair').getByRole('button', { name: 'Remove the resource' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('status')).toHaveText('Resource “Old report” removed.');
  await expect(page.getByTestId('status').locator('span[lang="en"]')).toHaveText('Old report');
});

test('turning the Claims and evidence tab on lists its problems at once, and off takes them away, with no edit', async ({ page }) => {
  await opened(page);
  const before = await rows(page).count();
  await toggleCse(page);
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await expect(row(page, 'Goal G3 has no evidence and no argument under it')).toHaveCount(1);
  // Only challenged is not supported; undeveloped says so itself.
  await expect(row(page, 'Goal G5 has no evidence and no argument under it')).toHaveCount(1);
  await expect(row(page, 'Goal G4 has no evidence and no argument under it')).toHaveCount(0);
  await expect(rows(page)).toHaveCount(before + 2);
  await expect(page.getByRole('tab', { name: `Problems (${before + 2})` })).toBeVisible();
  expect(await revision(page)).toBe(1);
  await toggleCse(page);
  await expect(row(page, 'AF-REG-004')).toHaveCount(0);
  await expect(rows(page)).toHaveCount(before);
  expect(await revision(page)).toBe(1);
});

test('choosing a problem shows its node; one about a term offers to open it in the Glossary tab', async ({ page }) => {
  await opened(page);
  await row(page, 'Solution Sn2 has no location').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn2');
  // A term: nothing drawn is selected, and the list stays (PL13).
  await row(page, 'The term “Hazard analysis” has no definition.').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn2');
  await expect(list(page)).toBeVisible();
  // The arrows pass it and stay in the list.
  await page.keyboard.press('ArrowDown');
  await expect(list(page)).toBeVisible();
  await page.keyboard.press('ArrowUp');
  await expect(list(page)).toBeVisible();
  // Its action opens the term in the Glossary tab.
  await page.getByTestId('problem-term').getByRole('button', { name: 'Open in Glossary' }).click();
  await expect(page.getByTestId('glossary-panel')).toBeVisible();
  await expect(page.getByTestId('glossary-name')).toHaveValue('Hazard analysis');
  // A Resource is drawn nowhere: nothing is selected, and no term action.
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await row(page, 'The resource “Old report” is cited by nothing.').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn2');
  await expect(page.getByTestId('problem-term')).toHaveCount(0);
});

test('in Japanese: the same problems, in Japanese words', async ({ page }) => {
  await opened(page, '&lang=ja');
  const name = '問題';
  await expect(row(page, 'Sn9 は何も支持せず', name)).toHaveCount(1);
  await expect(row(page, '2 個の用語が「ODD」という語を持つ', name)).toHaveCount(1);
  await expect(row(page, '用語「Hazard analysis」に定義がありません。', name)).toHaveCount(1);
  await expect(row(page, '「SOTIF」は用語集で定義されていません。', name)).toHaveCount(1);
});
