// Element Properties says who accepted each proposal that changed the
// element, and when (#1947), under Review, in English and Japanese; the id
// leads to the proposal in the Review tab.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';

const SAMPLE = 'prechecks.sacm.xmi';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

for (const [language, said, heading] of [
  ['en', /^Accepted by Ana, .+\.$/, 'Accepted proposals (1)'],
  ['ja', /^Ana が .+ に承認。$/, '承認済みの提案（1 件）'],
] as const)
  test(`an accepted proposal is on the element it changed, with who accepted it (${language})`, async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem('assurance-forge.reviewer.v1', 'Ana'));
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`/?sample=${SAMPLE}&lang=${language}`);
    await expect.poll(async () => (await hook(page))?.revision).toBe(1);
    await page.getByRole('tree').getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
    await expect.poll(async () => (await hook(page)).selected).toBe('G3');
    const accepted = page.getByTestId('element-review-accepted');
    await expect(page.getByTestId('element-review')).toBeVisible();
    await expect(accepted).toHaveCount(0);
    await reviewTab(page);
    await page.getByTestId('review-propose-new').click();
    await expect(page.getByTestId('proposal-banner')).toContainText('P1');
    // The statement written in the case, not its place for a translation.
    if (language === 'ja') await showLanguage(page, 'EN');
    await page.getByTestId('element-statement').fill(PROPOSED);
    await page.locator('.af-canvas-host').focus();
    await reviewTab(page);
    await page.getByTestId('review-proposal-accept').click();
    await expect(accepted.getByRole('heading')).toHaveText(heading);
    await expect(accepted.getByTestId('element-review-accepted-by')).toHaveText(said);
    await accepted.getByRole('button', { name: 'P1' }).click();
    await expect(page.getByTestId('review-proposal').getByRole('heading', { level: 3 })).toContainText('P1');
    await expect(page.getByTestId('review-proposal-accepted')).toHaveText(said);
    // Undone, it changed nothing that is there now.
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('Control+z');
    await expect(accepted).toHaveCount(0);
  });
