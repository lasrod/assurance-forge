// A module, or the whole case, opened with an element selected (#811): from
// an away element's module, a contract table's reference, or a Problems row
// for a node the module shown does not draw. Once the new diagram's fit is
// made, the element is brought into view if the fit does not show it whole,
// no further than it must be (decided 7 December 2026 for a panel's choice,
// #810); one the fit shows whole leaves the view the fit.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

/** The sensing module is too wide to fit whole at the 10% least zoom (make_large_module.py). */
const LARGE = 'modular-large.sacm.xmi';

type Rect = { x: number; y: number; width: number; height: number };
type View = { scale: number; offsetX: number; offsetY: number };

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.getByRole('img', { name: 'GSN diagram' });
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const problems = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
const table = (page: Page) => page.getByTestId('contract-table');

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en&theme=light`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Shows a module from its Case Explorer row. */
async function showModule(page: Page, name: RegExp, id: string) {
  await explorer(page).getByRole('treeitem', { name }).click();
  await expect.poll(() => shown(page)).toBe(id);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** A node's bounds on the canvas, in CSS px from its top left corner. */
const onCanvas = (bounds: Rect, view: View) => ({
  left: bounds.x * view.scale + view.offsetX,
  top: bounds.y * view.scale + view.offsetY,
  right: (bounds.x + bounds.width) * view.scale + view.offsetX,
  bottom: (bounds.y + bounds.height) * view.scale + view.offsetY,
});

/** Whether the node is wholly on a canvas of `size`. */
const wholly = (bounds: Rect, view: View, size: { width: number; height: number }) => {
  const at = onCanvas(bounds, view);
  return at.left >= 0 && at.top >= 0 && at.right <= size.width && at.bottom <= size.height;
};

/**
 * Once `id` is selected in package `pkg`: the view as opened, the element's
 * bounds and the canvas's size; then the fit, from Fit to view, to compare.
 */
async function openedWith(page: Page, pkg: string | null, id: string) {
  await expect.poll(() => shown(page)).toBe(pkg);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const size = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  // The fit, once the canvas has been painted with it.
  const paints = state.paints;
  await page.getByRole('button', { name: 'Fit to view' }).click();
  await expect.poll(async () => (await hook(page)).paints).toBeGreaterThan(paints);
  const fitted = (await hook(page)).viewport!;
  expect((await hook(page)).selected).toBe(id);
  return { size, bounds, view, fitted };
}

/**
 * The element, which the fit leaves partly or wholly off the canvas, is
 * wholly in view, at the fit's zoom, moved from the fit no further than
 * brings it in: 16 px from the nearer edge on each axis that moved.
 */
function expectBroughtIn({ size, bounds, view, fitted }: Awaited<ReturnType<typeof openedWith>>) {
  expect(fitted.scale).toBe(0.1);
  expect(wholly(bounds, fitted, size)).toBe(false);
  expect(wholly(bounds, view, size)).toBe(true);
  expect(view.scale).toBe(fitted.scale);
  const at = onCanvas(bounds, view);
  expect(view.offsetX !== fitted.offsetX || view.offsetY !== fitted.offsetY).toBe(true);
  if (view.offsetX !== fitted.offsetX) expect(Math.min(Math.abs(at.left - 16), Math.abs(size.width - 16 - at.right))).toBeLessThan(0.5);
  if (view.offsetY !== fitted.offsetY) expect(Math.min(Math.abs(at.top - 16), Math.abs(size.height - 16 - at.bottom))).toBeLessThan(0.5);
}

/** The element is wholly in the fit, and the view as opened is exactly the fit. */
function expectTheFit({ size, bounds, view, fitted }: Awaited<ReturnType<typeof openedWith>>) {
  expect(wholly(bounds, fitted, size)).toBe(true);
  expect(view).toEqual(fitted);
}

/** Clicks an away element's module, which opens the module that holds the element it cites. */
async function clickAwayModule(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const symbol = diagram!.diagram.nodes.find((node) => node.id === id)!.away!.symbol;
  const view = viewport!;
  await page.mouse.click(
    box.x + (symbol.x + symbol.width / 2) * view.scale + view.offsetX,
    box.y + (symbol.y + symbol.height / 2) * view.scale + view.offsetY,
  );
}

/** Shows the contract module's table, and presses Enter on the reference that `text` names. */
async function chooseReference(page: Page, contract: RegExp, id: string, text: RegExp) {
  await showModule(page, contract, id);
  await page.getByTestId('contract-form').getByRole('radio', { name: 'Table' }).check();
  await expect(table(page)).toBeVisible();
  const reference = table(page).getByRole('grid', { name: 'References between participant modules', exact: true }).locator('tbody tr').filter({ hasText: text });
  await expect(reference).toHaveCount(1);
  await reference.click();
  await page.keyboard.press('Enter');
}

test.describe('a module too large to fit whole', () => {
  test("an away element's module opens with the element it cites brought into view", async ({ page }) => {
    await opened(page, LARGE);
    await showModule(page, /^Vehicle Argument/, 'pkg_vehicle');
    await clickAwayModule(page, 'v_away_last');
    expectBroughtIn(await openedWith(page, 'pkg_sensing', 's_G180'));
  });

  test("a contract table's reference opens its module with the away element brought into view", async ({ page }) => {
    await opened(page, LARGE);
    await chooseReference(page, /^VehicleContract/, 'contract_vehicle', /Passenger cars/);
    expectBroughtIn(await openedWith(page, 'pkg_sensing', 's_away_market'));
  });

  test('a Problems row for a node the module shown does not draw opens the whole case with it brought into view', async ({ page }) => {
    await opened(page, LARGE);
    await showModule(page, /^Vehicle Argument/, 'pkg_vehicle');
    await page.getByTestId('problem-counts').click();
    await problems(page).filter({ hasText: 'G101' }).filter({ hasText: 'undeveloped' }).click();
    expectBroughtIn(await openedWith(page, null, 's_G101'));
  });
});

test.describe('a module that fits whole', () => {
  test("an away element's module opens as the fit", async ({ page }) => {
    await opened(page, 'modular.sacm.xmi');
    await clickAwayModule(page, 'away_goal_interface');
    expectTheFit(await openedWith(page, 'pkg_braking', 'BG2'));
  });

  test("a contract table's reference opens its module as the fit", async ({ page }) => {
    await opened(page, 'contract-table.sacm.xmi');
    await chooseReference(page, /^VehicleContract/, 'contract_vehicle', /Passenger cars/);
    expectTheFit(await openedWith(page, 'pkg_sensing', 's_away_market'));
  });

  test('a Problems row for a node the module shown does not draw opens the whole case as the fit', async ({ page }) => {
    await opened(page, 'cross-module-checks.sacm.xmi');
    await showModule(page, /^Braking Argument/, 'pkg_braking');
    await page.getByTestId('problem-counts').click();
    await problems(page).filter({ hasText: 'AF-GSN-026' }).click();
    expectTheFit(await openedWith(page, null, 'v_G3'));
  });
});
