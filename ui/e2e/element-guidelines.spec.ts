// What a node is reviewed against, in Element Properties (milestone 3,
// step 5, G3; SG3, SG5): its SCCG role, its review profile and the profile's
// guidelines, by pass where it has passes, each opening in the Guidelines
// tab; and, for a node with no role, that SCCG has no profile for it.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const section = (page: Page) => page.getByTestId('element-guidelines');

async function opened(page: Page, sample: string, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** Selects a node from the Argument Navigator, by what its row says. */
async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

test('a claim: its role, its profile, and its guidelines in the profile’s four passes', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await select(page, /SubClaim_Architecture/, 'cl_sub_1');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Claim');
  await expect(page.getByTestId('element-sccg-profile')).toHaveText('Claim review (33)');
  await expect(page.getByTestId('element-sccg-pass')).toHaveCount(4);
  await expect(page.getByTestId('element-sccg-pass').first()).toContainText('Wording');
  await expect(section(page).getByRole('button', { name: 'CL.1' })).toBeVisible();
  await expect(section(page)).toContainText('SCCG 0.11.0');
});

test('a guideline opens in the Guidelines tab, shown whole', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await select(page, /BrakeFMEAReference/, 'ev_1');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Evidence');
  await expect(page.getByTestId('element-sccg-profile')).toContainText('Evidence review');
  // Evidence review has no passes: one list.
  await expect(page.getByTestId('element-sccg-pass')).toHaveCount(0);
  const link = section(page).getByRole('button', { name: 'EV.4' });
  await link.scrollIntoViewIfNeeded();
  await link.click();
  await expect(page.getByTestId('guidelines-panel')).toBeVisible();
  await expect(page.getByTestId('guideline-detail').getByRole('heading', { level: 3 })).toContainText('EV.4');
  await expect(page.getByRole('tree', { name: 'Guidelines' }).locator('[aria-selected="true"]')).toContainText('EV.4');
  // The node stays selected.
  expect((await hook(page)).selected).toBe('ev_1');
});

test('a counter goal is reviewed as a challenge; a node of unknown type has no profile', async ({ page }) => {
  await opened(page, 'challenges.sacm.xmi');
  await select(page, /cg_thin/, 'cg_thin');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Challenge');
  await expect(page.getByTestId('element-sccg-profile')).toContainText('Challenge review');
  await opened(page, 'evidence.sacm.xmi');
  await select(page, /X1/, 'X1');
  await expect(section(page)).toContainText('SCCG has no review profile for an element of this kind.');
  await expect(page.getByTestId('element-sccg-role')).toHaveCount(0);
});

test('opened from a challenge in the role order, a guideline is shown under Challenge, the focus following', async ({ page }) => {
  await opened(page, 'challenges.sacm.xmi');
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await page.getByRole('radio', { name: 'By element role' }).click();
  await select(page, /cg_thin/, 'cg_thin');
  const first = section(page).locator('button').first();
  const id = (await first.textContent()) ?? '';
  await first.focus();
  await page.keyboard.press('Enter');
  const chosen = page.getByRole('tree', { name: 'Guidelines' }).locator('[aria-selected="true"]');
  await expect(chosen).toContainText(id);
  await expect(chosen).toBeFocused();
  // Under the Challenge group, whichever other roles review it.
  await expect(chosen).toHaveAttribute('data-value', `g:challenge:${id}`);
});

test('in Japanese: the section’s words translated, the catalogue’s names as published', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi', '&lang=ja');
  await select(page, /SubClaim_Architecture/, 'cl_sub_1');
  await expect(section(page)).toContainText('ガイドライン');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('主張');
  await expect(page.getByTestId('element-sccg-profile')).toHaveText('Claim review（33 件）');
});
