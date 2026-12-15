// The whole case drawn on one canvas (#1304): a case of more than one module
// opens on its modules, and the file's row's menu draws the whole case.

import { expect, type Page } from '@playwright/test';
import { wait } from './waits';

/**
 * Shows the whole case from the Case Explorer's file row, in English or
 * Japanese, and waits for it to be drawn and fitted. `ifModules`: only when
 * the modules are shown, as a case of more than one module opens; a case of
 * one opens on the whole case already.
 */
export async function wholeCase(page: Page, { ifModules = false, timeout = wait(5_000) }: { ifModules?: boolean; timeout?: number } = {}) {
  const hook = () => page.evaluate(() => window.__assuranceForge!);
  const shown = (await hook()).diagram;
  if (ifModules && !(shown?.architecture === true && shown.package === null)) return;
  const before = shown?.layout ?? 0;
  await page.locator('.af-explorer').getByRole('tree').getByRole('treeitem').first().click({ button: 'right' });
  await page.getByRole('menu').getByRole('menuitemradio', { name: /^(Whole Case View|ケース全体ビュー)$/ }).click();
  await expect.poll(async () => (await hook()).diagram?.layout ?? 0, { timeout }).toBeGreaterThan(before);
  await expect.poll(async () => (await hook()).diagram?.architecture ?? null, { timeout }).toBe(false);
  await expect.poll(async () => (await hook()).viewport?.scale ?? null, { timeout }).not.toBeNull();
}
