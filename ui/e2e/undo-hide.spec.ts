// Undo after Hide problems like this takes back the hide, not an edit of
// the case (#2023), and the status says what was undone.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');

test('two edits, a kind hidden, shown and hidden again, and Undo twice: the case keeps both edits', async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.goto('/?sample=prechecks.sacm.xmi&theme=light&lang=en');
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  const statement = page.getByTestId('element-statement');
  for (const [text, revision] of [['First edit', 2], ['Second edit', 3]] as const) {
    await statement.fill(text);
    await statement.press('ControlOrMeta+Enter');
    await expect.poll(async () => (await hook(page)).revision).toBe(revision);
  }
  await page.getByTestId('problem-counts').click();
  const first = page.getByRole('listbox', { name: 'Problems' }).getByRole('option').first();
  const hide = async () => {
    await first.click({ button: 'right' });
    await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
    await expect(page.getByTestId('problems-hidden-kinds')).toBeVisible();
  };
  await hide();
  await page.getByTestId('problems-hidden-kinds').click();
  await page.getByRole('menu', { name: /Hidden kinds/ }).getByRole('menuitem').first().click();
  await expect(page.getByTestId('problems-hidden-kinds')).toHaveCount(0);
  await hide();

  // From Edit ▸ Undo, and by the key.
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
  await expect(page.getByTestId('problems-hidden-kinds')).toHaveCount(0);
  await expect(status(page)).toHaveText('Undone: “Texts with no language” hidden (AF-LANG-001).');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(page.getByTestId('problems-hidden-kinds')).toBeVisible();
  await expect(status(page)).toHaveText('Undone: “Texts with no language” shown again (AF-LANG-001).');
  expect((await hook(page)).revision).toBe(3);
  await expect(statement).toHaveValue('Second edit');

  // Redo goes the other way; then the hides taken back, the edit goes, and is said.
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect(status(page)).toHaveText('Redone: “Texts with no language” shown again (AF-LANG-001).');
  await expect(page.getByTestId('problems-hidden-kinds')).toHaveCount(0);
  for (let step = 0; step < 2; step += 1) await page.keyboard.press('ControlOrMeta+z');
  await expect(status(page)).toHaveText('Undone: “Texts with no language” hidden (AF-LANG-001).');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(statement).toHaveValue('First edit');
  await expect(status(page)).toHaveText('Undone: Description changed.');
});
