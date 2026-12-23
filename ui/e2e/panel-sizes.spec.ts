import { expect, test, type Page } from '@playwright/test';

// View ▸ Panel Sizes… (#1295): a panel sized by clicks alone (WCAG 2.5.7), on
// targets the splitters do not give (2.5.8).

async function opened(page: Page) {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });
}

async function sizes(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Panel Sizes…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Panel Sizes' });
  await expect(dialog).toBeVisible();
  return dialog;
}

const extent = (page: Page, name: string, side: 'width' | 'height') => async () => (await page.locator(`section[aria-label="${name}"], [role="region"][aria-label="${name}"]`).or(page.getByRole('region', { name, includeHidden: true })).first().boundingBox())![side];

test('a click makes a dock larger or smaller, a stacked panel too, and the size is kept', async ({ page }) => {
  await opened(page);
  const properties = extent(page, 'Element Properties', 'width');
  const explorer = extent(page, 'Case Explorer', 'height');
  const [wide, tall] = [await properties(), await explorer()];

  const dialog = await sizes(page);
  const larger = dialog.getByRole('button', { name: 'Make Element Properties width larger' });
  await larger.click();
  await expect.poll(properties).toBeGreaterThan(wide + 8);
  const grown = await properties();
  await dialog.getByRole('button', { name: 'Make Element Properties width smaller' }).click();
  await expect.poll(properties).toBeLessThan(grown - 8);
  await larger.click();
  await expect.poll(properties).toBeCloseTo(grown, 0);

  await dialog.getByRole('button', { name: 'Make Case Explorer height larger' }).click();
  await expect.poll(explorer).toBeGreaterThan(tall + 8);

  // Every button is a target of 24px or more.
  for (const button of await dialog.getByRole('button', { name: /^Make / }).all()) {
    const box = (await button.boundingBox())!;
    expect(Math.min(box.width, box.height)).toBeGreaterThanOrEqual(24);
  }

  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await page.reload();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });
  await expect.poll(properties).toBeCloseTo(grown, 0);
});

test('by keyboard, a panel at its smallest says so and the button keeps the focus', async ({ page }) => {
  await opened(page);
  const dialog = await sizes(page);
  const smaller = dialog.getByRole('button', { name: 'Make Element Properties width smaller' });
  // By key: Safari does not focus a button clicked. A press past the smallest does nothing.
  await smaller.focus();
  for (let press = 0; press < 20; press++) await page.keyboard.press('Enter');
  await expect(smaller).toHaveAttribute('aria-disabled', 'true');
  await expect(smaller).toBeFocused();
  await expect(smaller).toHaveAccessibleDescription('Already at its smallest');
});

test('with every panel closed, Panel Sizes… says there is none to size', async ({ page }) => {
  await opened(page);
  for (const name of ['Hide case explorer', 'Hide argument navigator', 'Hide element properties']) await page.getByRole('button', { name, exact: true }).click();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const item = page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Panel Sizes…' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toContainText('No panel is open');
});

test('in a narrow window the dock is sized by its height; too short as well, there is nothing to size', async ({ page }) => {
  await page.setViewportSize({ width: 560, height: 900 });
  await opened(page);
  await page.getByRole('button', { name: 'Problems (2)', exact: true }).click();
  const dialog = await sizes(page);
  const larger = dialog.getByRole('button', { name: 'Make Lower panels height larger' });
  await expect(larger).toHaveCount(1);
  await expect(dialog.getByRole('button', { name: /width/ })).toHaveCount(0);
  const height = async () => (await page.locator('.af-canvas-host').boundingBox())!.height;
  const before = await height();
  await larger.click();
  await expect.poll(height).toBeLessThan(before - 8);
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();

  await page.setViewportSize({ width: 560, height: 500 });
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const item = page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Panel Sizes…' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toContainText('The window is too small to size panels');
});
