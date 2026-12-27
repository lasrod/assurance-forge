// A dialog's body scrolls only for what is in it (#1848; DATUM's decision
// 0077): where a list or a text of ours scrolls inside it, the hidden words a
// screen reader reads there count for that scroller, not for the body, which
// otherwise scrolls into nothing and is one Tab stop more. A
// pattern's answers are held to the same in use-pattern.spec.ts.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const body = (page: Page) => page.getByRole('dialog').locator('.datum-dialog-body');
/** How far an element scrolls, in px. */
const room = (element: Element) => element.scrollHeight - element.clientHeight;

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(() => localStorage.setItem('assurance-forge.development.v1', 'true'));
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function bodyStays(page: Page) {
  await expect.poll(() => body(page).evaluate(room)).toBeLessThanOrEqual(0);
  await expect(body(page)).not.toHaveAttribute('tabindex', '0');
}

test('the review packet scrolls, and the dialog’s body does not', async ({ page }) => {
  await opened(page, 'review-packets.sacm.xmi');
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('element-review-packet').click();
  await expect(page.getByTestId('packet-profile')).toBeVisible();
  expect(await page.getByTestId('packet-dialog').evaluate((at) => (at.closest('.af-packet') ?? at.querySelector('.af-packet'))!.scrollHeight)).toBeGreaterThan(700);
  await bodyStays(page);
});

test('the guidelines of a finding scroll, and the dialog’s body does not', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-file').click();
  await expect(page.getByTestId('finding-picker')).toBeVisible();
  expect(await page.getByRole('dialog').locator('.datum-radio-list-body').evaluate(room)).toBeGreaterThan(0);
  await bodyStays(page);
});

test('the Agents dialog has nothing to scroll where it fits', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await page.getByTestId('agents-button').click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await bodyStays(page);
});
