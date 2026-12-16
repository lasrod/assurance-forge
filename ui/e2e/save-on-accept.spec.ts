// Save when I accept a proposal (SG9 of the agent save plan, option 1 of
// #1045): the browser does not offer it until it has a save that writes a
// file in place (question 6). Its Agents dialog shows no setting, and a
// setting kept from the desktop (the same storage, in a page served from
// the same place) saves nothing on accept: no download, and the case and
// its review stay not saved. The desktop, which offers it, is tried over
// CDP (`ui/scripts/desktop-save-on-accept.mjs`) and in af-desktop's tests.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, kept: string | null) {
  if (kept) await page.addInitScript((kept) => localStorage.setItem('assurance-forge.save-on-accept.v1', kept), kept);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

test('the browser offers no Save when I accept a proposal in the Agents dialog', async ({ page }) => {
  await opened(page, 'on');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  // The challenge setting is there; the save setting beside it is not.
  await expect(dialog.getByTestId('agents-challenges')).toBeVisible();
  await expect(dialog.getByTestId('agents-save-on-accept')).toHaveCount(0);
  await expect(dialog.getByRole('checkbox', { name: /Save when I accept a proposal/ })).toHaveCount(0);
});

test('a setting kept as on saves nothing on accept in the browser', async ({ page }) => {
  await opened(page, 'on');
  let downloads = 0;
  page.on('download', () => (downloads += 1));
  // A proposal on G3, made and closed from the Review tab.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await reviewTab(page);
  await page.getByTestId('review-propose-new').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByTestId('element-statement').fill(PROPOSED);
  await page.locator('canvas.af-canvas').focus();
  await reviewTab(page);
  await page.getByTestId('review-proposal-accept').click();
  await page.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 accepted.');
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
  await expect(page.getByTestId('review-modified')).toBeVisible();
  // Nothing follows the accept: a save would have downloaded by now, and
  // said so in the status.
  await page.waitForTimeout(1500);
  expect(downloads).toBe(0);
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 accepted.');
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
});
