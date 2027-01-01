import { expect, test, type Page } from '@playwright/test';
import { exactly } from './waits';

async function opened(page: Page) {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
}

async function viewMenu(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'View' })).toBeVisible();
}

test('the menu bar is a menu bar: File, Edit, Element, Review, View and Help, moved between by the arrow keys', async ({ page }) => {
  await opened(page);
  const bar = page.getByRole('menubar', { name: 'Menu' });
  await expect(bar.getByRole('menuitem')).toHaveText(['File', 'Edit', 'Element', 'Review', 'View', 'Help']);
  await bar.getByRole('menuitem', { name: 'File' }).focus();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Edit' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Element' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Review' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'View', exact: true })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(bar.getByRole('menuitem', { name: 'Help' })).toBeFocused();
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

test('Open… opens the file chooser while the core is at work', async ({ page }) => {
  // Each check holds the core for longer than a browser lets a key open a chooser.
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&slowChecks=7000');
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge))?.revision).toBe(1);
  await expect.poll(() => page.evaluate(() => (window.__assuranceForgeSent ?? []).some((call) => call.method === 'problems'))).toBe(true);
  await expect(page.getByTestId('problem-counts')).toHaveText('Checking…');
  const chooser = page.waitForEvent('filechooser', { timeout: exactly(3000) });
  await page.keyboard.press('ControlOrMeta+o');
  expect(await chooser).toBeTruthy();
  // The check is still not answered: the core was at work all that time.
  expect(await page.getByTestId('problem-counts').textContent()).toBe('Checking…');
});

test('Ctrl+O opens the file chooser', async ({ page }) => {
  // Start listening before navigation so the browser has enabled file
  // chooser interception by the time the keyboard shortcut runs.
  const chooser = page.waitForEvent('filechooser');
  await opened(page);
  await page.keyboard.press('ControlOrMeta+o');
  expect(await (await chooser).element().getAttribute('data-testid')).toBe('open-file');
});

test('View holds the panels, the Legend among them, Draw shared elements once and Appearance; File holds the case’s files; Review the review’s (#1453)', async ({ page }) => {
  await opened(page);
  await viewMenu(page);
  const view = page.getByRole('menu', { name: 'View' });
  await expect(view.getByRole('menuitemcheckbox')).toHaveText(['Find', 'Case Explorer', 'Argument Navigator', 'Element Properties', 'Problems', 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns', 'Claims and evidence', 'Legend', 'Draw shared elements once', 'Development mode', 'Hide recent files']);
  await expect(view.getByRole('menuitem')).toHaveText(['Panel Sizes…', 'Appearance']);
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
    /^Add a second language…/,
    /^Export/,
    /^Close/,
  ]);
  await page.keyboard.press('Escape');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem')).toHaveText([/^Undo/, /^Redo/, /^Find…/, /^Next Result/, /^Previous Result/, /^Back/]);
  await page.keyboard.press('Escape');
  // Asking an agent waits for one to be reached (DL16): in the browser, none is.
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'Review' }).getByRole('menuitem')).toHaveText([
    /^New finding…/,
    /^Open Review…/,
    /^Save Review/,
    /^Export Review as Markdown…/,
    /^Open Change File…/,
    /^Your name for reviews…/,
    /^Agents…/,
  ]);
  // Nothing selected: no finding is filed, and it says why.
  await expect(page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: /^New finding…/ })).toHaveAccessibleDescription('Select an element of the argument first.');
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

test('with no file open, Review’s items say why they are unavailable (#1453)', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  const review = page.getByRole('menu', { name: 'Review' });
  for (const name of [/^New finding…/, /^Open Review…/, /^Save Review/, /^Export Review as Markdown…/]) {
    await expect(review.getByRole('menuitem', { name })).toHaveAccessibleDescription('Open a file to review it.');
  }
});
