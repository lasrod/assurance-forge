// Why a proposal is proposed (AU8 of docs/roadmap/agent-authoring.md): the
// banner and the detail say it, as whoever proposed it wrote it; a person
// says why of their own proposal from the bar's More menu, and an agent's is
// not offered. The review comes from a report (ui/e2e/fixtures/why.review.json,
// written by the core's test `au8_the_interface_fixture_holds_an_agents_why_and_a_persons_proposal`):
// P1 an agent's with why, P2 a person's with none.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { reviewReady, reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/why.review.json', import.meta.url)), 'utf-8');
const WHY = 'The brake test report measures 38 m at 100 km/h; the claim said only that the brake is adequate.';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/657-g3';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)$/ }).getByRole('option');
const banner = (page: Page) => page.getByTestId('proposal-banner');
const row = (page: Page, id: string) => rows(page).and(reviewRow(page, id));
async function choose(page: Page, id: string) {
  await row(page, id).scrollIntoViewIfNeeded();
  await row(page, id).click();
  await reviewReady(page, id);
}

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 1100 });
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 26 } })),
  );
  await page.goto(`/?sample=${SAMPLE}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
  await expect(row(page, 'P2')).toHaveCount(1);
}

for (const [language, heading, tag] of [
  ['en', 'Why', 'Why: '],
  ['ja', '提案の理由', '理由: '],
] as const) {
  test(`an agent's why is in the banner and the detail (${language})`, async ({ page }, info) => {
    await opened(page, language);
    await choose(page, 'P1');
    await expect(banner(page)).toBeVisible();
    // The banner: one line, whole in its title.
    const said = page.getByTestId('proposal-why');
    await expect(said).toHaveText(`${tag}${WHY}`);
    await expect(said).toHaveAttribute('title', WHY);
    // The detail: under its own heading, whole.
    const why = page.getByTestId('review-proposal-why');
    await expect(why.getByRole('heading', { level: 4 })).toHaveText(heading);
    await expect(why.locator('blockquote')).toHaveText(WHY);
    // An agent's why is the agent's: not offered to change.
    await page.getByTestId('review-proposal-more').click();
    await expect(page.getByRole('menuitem', { name: /Remove|削除/ })).toBeVisible();
    await expect(page.getByTestId('review-proposal-why-edit')).toHaveCount(0);
    await page.keyboard.press('Escape');
    if (info.project.name === 'chromium') {
      await page.screenshot({ path: `${SHOTS}/why-${language}.png` });
      await banner(page).screenshot({ path: `${SHOTS}/why-banner-${language}.png` });
      await page.getByTestId('review-proposal').screenshot({ path: `${SHOTS}/why-detail-${language}.png` });
    }
  });
}

test('a person says why of their own proposal, and clears it', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  await expect(banner(page)).toContainText('Previewing P2');
  await expect(page.getByTestId('proposal-why')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-why')).toHaveCount(0);
  await page.getByTestId('review-proposal-more').click();
  await page.getByRole('menuitem', { name: 'Say why…' }).click();
  const field = page.getByTestId('review-proposal-why-field');
  await expect(field).toBeFocused();
  await field.fill('F2 asks how the claim is bounded.');
  await page.getByTestId('review-proposal-why-save').click();
  await expect(page.getByTestId('review-proposal-why').locator('blockquote')).toHaveText('F2 asks how the claim is bounded.');
  await expect(page.getByTestId('proposal-why')).toHaveText('Why: F2 asks how the claim is bounded.');
  await expect(field).toHaveCount(0);
  // Asked again, it starts from what it says; emptied, it says nothing.
  await page.getByTestId('review-proposal-more').click();
  await page.getByRole('menuitem', { name: 'Say why…' }).click();
  await expect(field).toHaveValue('F2 asks how the claim is bounded.');
  await field.fill('');
  await field.press('Enter');
  await expect(page.getByTestId('review-proposal-why')).toHaveCount(0);
  // Said as cleared, not saved (#1054).
  await expect(page.getByTestId('status')).toHaveText('Cleared why P2 is proposed.');
  await expect(page.getByTestId('proposal-why')).toHaveCount(0);
});

test('Say why, saved or cancelled by keyboard, leaves focus on what is still there (#1043)', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  const more = page.getByTestId('review-proposal-more');
  const field = page.getByTestId('review-proposal-why-field');
  await more.click();
  await page.getByRole('menuitem', { name: 'Say why…' }).click();
  await expect(field).toBeFocused();
  // Cancelled: back on More, which opened it.
  await page.getByTestId('review-detail').getByRole('button', { name: 'Cancel' }).focus();
  await page.keyboard.press('Enter');
  await expect(field).toHaveCount(0);
  await expect(more).toBeFocused();
  // Saved with Enter: on the proposal's heading.
  await more.click();
  await page.getByRole('menuitem', { name: 'Say why…' }).click();
  await field.fill('F2 asks how the claim is bounded.');
  await field.press('Enter');
  await expect(field).toHaveCount(0);
  await expect(page.getByTestId('review-proposal').locator('h3')).toBeFocused();
  expect(await page.evaluate(() => document.activeElement?.tagName)).not.toBe('BODY');
  // The heading focused says nothing new: the status line says it was saved (#1054).
  await expect(page.getByTestId('status')).toHaveText('Saved why P2 is proposed.');
  // Saved by mouse too, where a click focuses nothing (WebKit).
  await more.click();
  await page.getByRole('menuitem', { name: 'Say why…' }).click();
  await field.fill('F2 asks how the claim is bounded, in metres.');
  await page.getByTestId('review-proposal-why-save').click();
  await expect(field).toHaveCount(0);
  await expect(page.getByTestId('review-proposal').locator('h3')).toBeFocused();
});
