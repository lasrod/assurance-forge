// The Legend (#1320, option B): a panel off until turned on, from View ▸
// Panels or from the Legend toggle after Fit, docked as a tab beside Element
// Properties. "In this case" lists the symbols the diagram shown draws, "All"
// every symbol, each drawn by the canvas's painter; the choice stays at the
// top while the list scrolls.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample = 'assurance-forge-example.sacm.xmi', query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await wholeCase(page, { ifModules: true });
}

const toggle = (page: Page) => page.getByTestId('legend-toggle');
const panel = (page: Page) => page.getByTestId('legend-panel');
const tab = (page: Page, name: string) => page.getByRole('tab', { name, exact: true });
const symbols = (page: Page) => panel(page).locator('.af-legend-entry').evaluateAll((each) => each.map((entry) => entry.getAttribute('data-symbol')));

test('the Legend is off at first, and its toggle after Fit adds it as a tab beside Element and removes it', async ({ page }) => {
  await opened(page);
  await expect(panel(page)).toHaveCount(0);
  await expect(tab(page, 'Legend')).toHaveCount(0);
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'false');
  // After Fit, in the bar above the diagram.
  const fit = await page.getByRole('button', { name: 'Fit to view' }).boundingBox();
  const legend = await toggle(page).boundingBox();
  expect(legend!.x).toBeGreaterThan(fit!.x);
  await toggle(page).click();
  await expect(panel(page)).toBeVisible();
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByRole('tab')).toContainText(['Element', 'Legend']);
  await expect(tab(page, 'Legend')).toHaveAttribute('aria-selected', 'true');
  // Element chosen: the Legend is on but not shown, and the toggle shows it.
  await tab(page, 'Element').click();
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'false');
  await toggle(page).click();
  await expect(tab(page, 'Legend')).toHaveAttribute('aria-selected', 'true');
  // Shown, the toggle removes it, as View ▸ Panels does; pressed by a click that does not focus it, as in Safari,
  // with the focus in the panel, the focus goes to the toggle, never to the page.
  await panel(page).getByRole('radio', { name: /^All/ }).focus();
  await toggle(page).evaluate((button) => (button as HTMLButtonElement).click());
  await expect(tab(page, 'Legend')).toHaveCount(0);
  await expect(panel(page)).toHaveCount(0);
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'false');
  await expect(toggle(page)).toBeFocused();
});

test('View ▸ Panels turns the Legend on and off, and its toggle says so', async ({ page }) => {
  await opened(page);
  const item = () => page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox', { name: 'Legend', exact: true });
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(item()).toHaveAttribute('aria-checked', 'false');
  await item().click();
  await page.keyboard.press('Escape');
  await expect(tab(page, 'Legend')).toHaveAttribute('aria-selected', 'true');
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'true');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(item()).toHaveAttribute('aria-checked', 'true');
  await item().click();
  await page.keyboard.press('Escape');
  await expect(tab(page, 'Legend')).toHaveCount(0);
  await expect(toggle(page)).toHaveAttribute('aria-pressed', 'false');
});

test('In this case lists what the diagram draws, All every symbol, and the choice stays in sight as the list scrolls', async ({ page }) => {
  await opened(page);
  await toggle(page).click();
  const inCase = panel(page).getByRole('radio', { name: /^In this case/ });
  const all = panel(page).getByRole('radio', { name: /^All/ });
  await expect(inCase).toBeChecked();
  // The example draws these, and no away element, ball or module reference.
  await expect.poll(() => symbols(page)).toEqual([
    'goal',
    'strategy',
    'solution',
    'context',
    'assumption',
    'justification',
    'supportedBy',
    'inContextOf',
    'undeveloped',
    'assuranceClaimPoint',
    'challenge',
  ]);
  await expect(inCase).toHaveAccessibleName('In this case (11)');
  await expect(panel(page).getByRole('heading', { name: 'Confidence and challenge' })).toBeVisible();
  // Each entry: its symbol, drawn, then its name and its meaning.
  const goal = panel(page).locator('[data-symbol="goal"]');
  await expect(goal).toContainText('Goal');
  await expect(goal).toContainText('A claim the argument shows to be true.');
  const painted = await goal.locator('canvas').evaluate((canvas: HTMLCanvasElement) => {
    const data = canvas.getContext('2d')!.getImageData(0, 0, canvas.width, canvas.height).data;
    const first = data.slice(0, 4).join();
    for (let i = 0; i < data.length; i += 4) if (data.slice(i, i + 4).join() !== first) return true;
    return false;
  });
  expect(painted).toBe(true);

  await all.check();
  await expect.poll(async () => (await symbols(page)).length).toBe(34);
  await expect(all).toHaveAccessibleName('All (34)');
  // Scrolled to the end, the choice is still at the top of the panel.
  await panel(page).locator('[data-symbol="defeated"]').scrollIntoViewIfNeeded();
  const bar = await panel(page).locator('.af-legend-bar').boundingBox();
  const heading = await page.getByRole('tab', { name: 'Legend', exact: true }).boundingBox();
  expect(bar!.y).toBeGreaterThan(heading!.y);
  expect(bar!.y).toBeLessThan(heading!.y + 80);
  await expect(all).toBeInViewport();
  await expect(panel(page).locator('[data-symbol="defeated"]')).toBeInViewport();
});

test('In this case follows the diagram shown: an away element in an argument view, the module symbols in the architecture view (#1683)', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await toggle(page).click();
  await expect.poll(async () => (await symbols(page)).some((symbol) => symbol?.startsWith('away'))).toBe(true);
  expect(await symbols(page)).not.toContain('module');
  await page.locator('.af-explorer').getByRole('tree').getByRole('treeitem', { name: 'Architecture Assurance case' }).click();
  await expect.poll(async () => (await hook(page)).diagram?.architecture).toBe(true);
  await expect
    .poll(() => symbols(page))
    .toEqual(['module', 'contractModule', 'interfaceConnector', 'moduleSupportedBy', 'moduleInContextOf', 'moduleComposite', 'moduleBothWays']);
  await expect(panel(page).getByRole('radio', { name: /^In this case/ })).toHaveAccessibleName('In this case (7)');
  await expect(panel(page).getByRole('heading', { name: 'Architecture view' })).toBeVisible();
  await expect(panel(page).locator('[data-symbol="moduleBothWays"]')).toContainText('Each arrowhead is read by itself: support, context or both.');
});

test('in Japanese: the architecture view’s symbols', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi', '&lang=ja');
  await toggle(page).click();
  await page.locator('.af-explorer').getByRole('tree').getByRole('treeitem', { name: /^Architecture アシュアランスケース/ }).click();
  await expect(panel(page).getByRole('heading', { name: 'アーキテクチャビュー' })).toBeVisible();
  await expect(panel(page).locator('[data-symbol="moduleComposite"]')).toContainText('モジュールの複合関係');
});
