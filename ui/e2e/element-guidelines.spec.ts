// What a node is reviewed against, in Element Properties' Review section
// (milestone 3, step 5, G3, as milestone 4, step 1, FI7 changed it): its
// SCCG role and review profile on one line, the profile's guidelines a link
// away in the Guidelines tab; and, for a node with no role, that SCCG has no
// profile for it.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const section = (page: Page) => page.getByTestId('element-review');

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

test('a claim: its role and profile on one line, and no list of its 35 guidelines', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await select(page, /SubClaim_Architecture/, 'cl_sub_1');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Claim');
  // The role is read with its name: aria-label on a span with no role is not (#1298).
  await expect(page.getByTestId('element-sccg-role')).not.toHaveAttribute('aria-label');
  await expect(page.getByTestId('element-review').locator('.af-review-profile')).toContainText(/^SCCG role:\u00A0Claim/);
  await expect(page.getByTestId('element-sccg-profile')).toHaveText('Claim review');
  await expect(page.getByTestId('element-sccg-guidelines')).toHaveText('35 guidelines');
  // The guidelines are in the filing picker and the Guidelines tab, not here.
  await expect(section(page).getByRole('button', { name: 'CL.1', exact: true })).toHaveCount(0);
  await expect(section(page).getByRole('group', { name: 'By hand' }).getByRole('button', { name: 'New finding…' })).toBeVisible();
  await expect(section(page)).toContainText(/SCCG \d+\.\d+\.\d+/);
});

test('the profile’s guidelines open in the Guidelines tab', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await select(page, /BrakeFMEAReference/, 'ev_1');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Evidence');
  await expect(page.getByTestId('element-sccg-profile')).toContainText('Evidence review');
  await page.getByTestId('element-sccg-guidelines').click();
  await expect(page.getByTestId('guidelines-panel')).toBeVisible();
  // The profile's first guideline, chosen and shown whole.
  await expect(page.getByTestId('guideline-detail')).toBeVisible();
  await expect(page.getByRole('tree', { name: 'Guidelines' }).locator('[aria-selected="true"]')).toBeVisible();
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
  // No profile: no Review section, rather than a sentence saying so (EP17).
  await expect(section(page)).toHaveCount(0);
  await expect(page.getByTestId('element-sccg-role')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'New finding…' })).toHaveCount(0);
});

test('opened from a challenge in the role order, the profile’s guidelines are shown under Challenge, the focus following', async ({ page }) => {
  await opened(page, 'challenges.sacm.xmi');
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await page.getByRole('radio', { name: 'By element role' }).click();
  await select(page, /cg_thin/, 'cg_thin');
  const link = page.getByTestId('element-sccg-guidelines');
  await link.focus();
  await page.keyboard.press('Enter');
  const chosen = page.getByRole('tree', { name: 'Guidelines' }).locator('[aria-selected="true"]');
  await expect(chosen).toBeFocused();
  // Under the Challenge group, whichever other roles review it.
  await expect(chosen).toHaveAttribute('data-value', /^g:challenge:/);
});

test('in Japanese: the section’s words translated, the catalogue’s names as published', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi', '&lang=ja');
  await select(page, /SubClaim_Architecture/, 'cl_sub_1');
  await expect(section(page)).toContainText('レビュー');
  await expect(page.getByTestId('element-sccg-role')).toHaveText('主張');
  await expect(page.getByTestId('element-sccg-profile')).toHaveText('Claim review');
  await expect(page.getByTestId('element-sccg-guidelines')).toHaveText('ガイドライン 35 件');
});
