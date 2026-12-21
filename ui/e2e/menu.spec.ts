import { expect, test, type Page } from '@playwright/test';

async function opened(page: Page) {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
}

async function viewMenu(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'View' })).toBeVisible();
}

test('the menu bar is a menu bar: File, Edit, Element and View, moved between by the arrow keys', async ({ page }) => {
  await opened(page);
  const bar = page.getByRole('menubar', { name: 'Menu' });
  await expect(bar.getByRole('menuitem')).toHaveText(['File', 'Edit', 'Element', 'View']);
  await bar.getByRole('menuitem', { name: 'File' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Edit' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Element' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'View' })).toBeFocused();
});

test('File ▸ Open… opens the file chooser, and the file opens', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  const chooser = page.waitForEvent('filechooser');
  // The name includes the shortcut text, which DATUM's MenuItem renders inside the item.
  await page.getByRole('menuitem', { name: /^Open…/ }).click();
  await (await chooser).setFiles('../testdata/sacm/safety-case-sanitized-strict.sacm.xmi');
  await expect(page.getByTestId('status')).toContainText('271 nodes');
});

test('Ctrl+O opens the file chooser', async ({ page }) => {
  await opened(page);
  const chooser = page.waitForEvent('filechooser');
  await page.keyboard.press('ControlOrMeta+o');
  expect(await chooser).toBeTruthy();
});

test('View holds the panels, the Legend among them, Draw shared elements once, Agents (MCP)… and Appearance; File holds New Case, New Pattern…, Open…, Open Recent, Import GSN Metamodel File…, Save, Linked Files…, the review items, Export and Close', async ({ page }) => {
  await opened(page);
  await viewMenu(page);
  const view = page.getByRole('menu', { name: 'View' });
  await expect(view.getByRole('menuitemcheckbox')).toHaveText(['Case Explorer', 'Argument Navigator', 'Element Properties', 'Problems', 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns', 'Claims and evidence', 'Legend', 'Draw shared elements once', 'Development mode']);
  // Agents (MCP)… in the browser too, since milestone 5, step 3.
  await expect(view.getByRole('menuitem')).toHaveText(['Agents (MCP)…', 'Appearance']);
  await page.keyboard.press('Escape');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  // From the start of each: an unavailable item's reason is its description, inside it.
  await expect(page.getByRole('menu', { name: 'File' }).getByRole('menuitem')).toHaveText([
    /^New Case/,
    /^New Pattern…/,
    /^Open…/,
    /^Open Recent/,
    /^Import GSN Metamodel File…/,
    /^Save/,
    /^Linked Files…/,
    /^Open Review…/,
    /^Save Review/,
    /^Export Review as Markdown…/,
    /^Export/,
    /^Close/,
  ]);
});

test('View ▸ Appearance ▸ Theme and Language switch them', async ({ page }) => {
  await opened(page);
  await viewMenu(page);
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Theme' }).click();
  await page.getByRole('menuitemradio', { name: 'Dark' }).click();
  await expect.poll(() => page.locator('[data-datum-theme]').first().getAttribute('data-datum-theme')).toBe('dark');
  await viewMenu(page);
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect(page.getByRole('menuitem', { name: '表示', exact: true })).toBeVisible();
  await expect(page.getByTestId('status')).toContainText('ノード 8 個');
});
