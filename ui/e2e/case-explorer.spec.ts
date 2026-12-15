// What the Case Explorer's rows show (#1304, #1306, #1309): a case of more
// than one module opens on its modules, the whole case's architecture view,
// and its file's row shows them, the whole case drawn on request from the
// file's row's menu; a case of one module opens on its argument. The case's
// row has no menu item that repeats choosing it. An argument interface's row
// shows its module, with what it publishes drawn as selected, so the canvas
// shows what the selected row names and the Diagram / Table switch follows it.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const fileRow = (page: Page) => explorer(page).getByRole('treeitem').first();
const shown = async (page: Page) => {
  const diagram = (await hook(page)).diagram;
  return diagram ? { package: diagram.package, architecture: diagram.architecture } : null;
};

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Waits for the layout `before` was not: the view asked for is drawn and fitted. */
async function relaid(page: Page, before: number) {
  await expect.poll(async () => (await hook(page)).diagram?.layout ?? 0).toBeGreaterThan(before);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

test('a case of several modules opens on its modules, and the whole case is drawn on request', async ({ page }) => {
  await opened(page, 'contract.sacm.xmi');
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  await expect(canvas(page)).toHaveAttribute('aria-label', 'GSN architecture view');
  await expect(fileRow(page)).toHaveAttribute('aria-selected', 'true');

  // The whole case, from the file's row's menu; the file's row stays selected.
  let layout = (await hook(page)).diagram!.layout;
  await fileRow(page).click({ button: 'right' });
  const menu = page.getByRole('menu', { name: /^Case Explorer: / });
  await expect(menu.getByRole('menuitem').first()).toHaveText('Whole Case Diagram');
  await menu.getByRole('menuitem', { name: 'Whole Case Diagram' }).click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: null, architecture: false });
  await expect(canvas(page)).toHaveAttribute('aria-label', 'GSN diagram');
  await expect(fileRow(page)).toHaveAttribute('aria-selected', 'true');

  // Choosing the file's row shows the modules again.
  layout = (await hook(page)).diagram!.layout;
  await fileRow(page).click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  await expect(fileRow(page)).toHaveAttribute('aria-selected', 'true');

  // The case's row shows the same view, and its menu does not repeat it (#1306).
  await row(page, /^ContractModule Assurance case/).click();
  await expect(row(page, /^ContractModule Assurance case/)).toHaveAttribute('aria-selected', 'true');
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  await row(page, /^ContractModule Assurance case/).click({ button: 'right' });
  const caseMenu = page.getByRole('menu', { name: 'Case Explorer: ContractModule' });
  await expect(caseMenu.getByRole('menuitem').first()).toBeVisible();
  await expect(caseMenu.getByRole('menuitem', { name: 'Architecture View' })).toHaveCount(0);
  await expect(caseMenu.getByRole('menuitem', { name: 'Whole Case Diagram' })).toHaveCount(0);
});

test('a case of one module opens on its argument, and its file’s row offers no whole case', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  expect(await shown(page)).toEqual({ package: null, architecture: false });
  await fileRow(page).click({ button: 'right' });
  const menu = page.getByRole('menu', { name: /^Case Explorer: / });
  await expect(menu.getByRole('menuitem').first()).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Whole Case Diagram' })).toHaveCount(0);
});

test('an argument interface’s row shows its module with what it publishes selected, and the switch follows the canvas', async ({ page }) => {
  await opened(page, 'contract.sacm.xmi');
  // A contract module first: its Diagram / Table switch.
  await row(page, /^BrakingContract /).click();
  await expect.poll(async () => (await shown(page))?.package).toBe('contract_braking');
  await expect(page.getByTestId('contract-form')).toBeVisible();

  // The interface's row: its module, what it publishes drawn as selected, and no switch.
  await row(page, /^BrakingInterface /).click();
  await expect.poll(async () => (await shown(page))?.package).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).chosen ?? []).toEqual(['BG1', 'BC1']);
  await expect(row(page, /^BrakingInterface /)).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByTestId('contract-form')).toHaveCount(0);
  expect((await hook(page)).selected).toBeNull();

  // A node selected on the canvas ends it: the module's row is the selected one.
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === 'BG1')!.shape.rect;
  const view = state.viewport!;
  await page.mouse.click(box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX, box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe('BG1');
  await expect.poll(async () => (await hook(page)).chosen ?? []).toEqual([]);
  await expect(row(page, /^Braking Argument/)).toHaveAttribute('aria-selected', 'true');

  // Another module's interface: that module shown, its own marked.
  await row(page, /^VehicleInterface /).click();
  await expect.poll(async () => (await shown(page))?.package).toBe('pkg_vehicle');
  await expect.poll(async () => ((await hook(page)).chosen ?? []).length).toBeGreaterThan(0);
  await expect(row(page, /^VehicleInterface /)).toHaveAttribute('aria-selected', 'true');
});
