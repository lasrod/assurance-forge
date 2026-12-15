// #1307 (decided by the maintainer on 15 December 2026): a text with no
// language is read as English, and marked so wherever it is shown, though
// nothing is written to the file. A file with such texts says so in
// Problems (AF-LANG-001), as information, and its repair is the dialog that
// tags them with the language the person chooses (#1195, W92).

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'untagged.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const list = (page: Page) => page.getByRole('listbox', { name: 'Problems' });
const row = (page: Page, text: string | RegExp) => list(page).getByRole('option').filter({ hasText: text });
const dialog = (page: Page) => page.getByRole('dialog');
const navigator = (page: Page) => page.getByRole('tree', { name: 'Argument Navigator' });
const UNTAGGED = 'The case has texts with no language, so they are treated as English.';

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(() => revision(page)).toBe(1);
}

test('a text with no language is marked English in the lists, and the file is not changed', async ({ page }) => {
  await opened(page);
  // The Argument Navigator: G1's name and statement have no `lang` in the file.
  const g1 = navigator(page).getByRole('treeitem', { name: /Bremsen/ }).first();
  await expect(g1.locator('[lang="en"]').first()).toHaveText('Bremsen');
  await expect(navigator(page).locator('[lang=""]')).toHaveCount(0);
  // The Case Explorer's module name, and the Evidence tab's name and location.
  await expect(page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^Bremsargument/ }).locator('[lang="en"]')).toHaveText('Bremsargument');
  // Nothing was written: the case is at the revision it opened at, and nothing tagged it.
  expect(await revision(page)).toBe(1);
  expect(await page.evaluate(() => (window.__assuranceForgeSent ?? []).some((call) => call.method === 'tagUntagged'))).toBe(false);
});

test('Problems offers the dialog that tags the texts with no language, and the problem goes once they are tagged', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  await expect(list(page)).toBeVisible();
  const untagged = row(page, UNTAGGED);
  // Information, in the File filter: nothing is wrong.
  await expect(untagged.getByRole('img', { name: 'Information' })).toBeVisible();
  await expect(untagged).toContainText('AF-LANG-001');
  await untagged.click();
  const repair = page.getByTestId('problem-repair').getByRole('button', { name: 'Set language of untagged texts…' });
  await repair.click();
  await expect(dialog(page)).toHaveAccessibleName('Language of untagged texts');
  // Counted as it opens; nothing chosen (LG8).
  await expect(page.getByTestId('untagged-without')).toContainText('11');
  // Cancelled, the focus goes back to the repair, and nothing changes.
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(repair).toBeFocused();
  expect(await revision(page)).toBe(1);
  // Tagged German, as the case is written.
  await repair.click();
  await dialog(page).getByTestId('untagged-language').getByRole('button').click();
  await page.getByRole('listbox').getByRole('option', { name: 'Other language' }).click();
  await dialog(page).getByTestId('untagged-tag').fill('de');
  await expect(page.getByTestId('untagged-to-tag')).toContainText('11');
  await page.getByTestId('untagged-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('status')).toContainText('Tagged 11 texts as German.');
  await expect(row(page, UNTAGGED)).toHaveCount(0);
  // The Navigator marks them German now.
  await expect(navigator(page).getByRole('treeitem', { name: /Bremsen/ }).first().locator('[lang="de"]').first()).toHaveText('Bremsen');
});

test('while a proposal is shown, the texts with no language are not tagged from Problems, which says why', async ({ page }) => {
  await opened(page);
  // A proposal started on a node.
  await navigator(page).getByRole('treeitem').first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByTestId('problem-counts').click();
  await row(page, UNTAGGED).click();
  await expect(page.getByTestId('problem-repair')).toHaveCount(0);
  const repair = page.getByTestId('problem-repair-refused').getByRole('button', { name: 'Repair' });
  await expect(repair).toHaveAttribute('aria-disabled', 'true');
  await expect(repair).toHaveAccessibleDescription('Not while previewing a proposal');
  await repair.click({ force: true });
  await expect(dialog(page)).toBeHidden();
});

test('the problem is worded in Japanese too', async ({ page }) => {
  await opened(page, 'ja');
  await page.getByTestId('problem-counts').click();
  const untagged = page.getByRole('listbox', { name: '問題' }).getByRole('option').filter({ hasText: 'ケースに言語のないテキストがあるため、英語として扱っています。' });
  await expect(untagged).toHaveCount(1);
  await untagged.click();
  await expect(page.getByTestId('problem-repair').getByRole('button', { name: '言語のないテキストに言語を設定…' })).toBeVisible();
});
