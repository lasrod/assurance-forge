// A module holding modules (MX21 a of the modular plan, M10): New Module… on
// a module of modules' row adds one inside it, and New Module Inside… on an
// empty module; a module of modules with no argument opens its
// architecture view (contracts plan K3, CA9); the two refusals (a
// module inside a package that holds an argument, a node into a package
// that holds modules); and a file that mixes them drawn as it is.

import { expect, test, type Page } from '@playwright/test';
import { menuReason } from './patterns';

const NESTED = 'nested-modules.sacm.xmi';
const MIXED = 'nested-modules-mixed.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const status = (page: Page) => page.getByTestId('status');
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const architecture = async (page: Page) => (await hook(page)).diagram?.architecture ?? null;
const revision = async (page: Page) => (await hook(page)).revision;
const dialog = (page: Page) => page.getByRole('dialog');

async function opened(page: Page, sample: string, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Opens the menu of the node `id` by a right-click on it. */
async function menuOf(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

test('a module of modules opens its architecture view, and New Module… on its row adds one inside it', async ({ page }) => {
  await opened(page, NESTED);
  // Its row says what it is; chosen, it shows its architecture view (CA9).
  await expect(row(page, /^System (Modules|Argument and modules)$/)).toContainText('Modules');
  await row(page, /^System (Modules|Argument and modules)$/).click();
  await expect.poll(() => shown(page)).toBe('pkg_system');
  expect(await architecture(page)).toBe(true);
  // A module it holds opens its argument.
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  expect(await architecture(page)).toBe(false);

  // New Module… on its row: inside it, named in the dialog's title.
  await row(page, /^System (Modules|Argument and modules)$/).click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Case Explorer: System' });
  await expect(menu.getByRole('menuitem')).toHaveText(['Architecture View', 'New Module…', 'New Contract Module…', 'Rename Module…', /^Remove Module/]);
  await menu.getByRole('menuitem', { name: 'New Module…' }).click();
  await expect(dialog(page).getByRole('heading')).toHaveText('New module in System');
  await dialog(page).getByTestId('module-name').fill('Steering');
  await dialog(page).getByTestId('module-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Module Steering added inside System.');
  await expect.poll(() => revision(page)).toBe(2);
  // Shown, selected, and a module of System: as deep as Vehicle.
  const steering = row(page, /^Steering/);
  await expect(steering).toHaveAttribute('aria-selected', 'true');
  await expect(steering).toHaveAttribute('aria-level', (await row(page, 'Vehicle Argument').getAttribute('aria-level'))!);
  const made = await shown(page);
  expect(made).not.toBeNull();
  expect(made).not.toBe('pkg_vehicle');

  // One undo takes it back; System still holds its two modules.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Steering/)).toHaveCount(0);
  await expect(row(page, /^System (Modules|Argument and modules)$/)).toContainText('Modules');
});

test('New Module Inside… on an empty module makes it a module of modules, whose canvas then takes no goal', async ({ page }) => {
  await opened(page, NESTED);
  // An empty module beside Operations.
  await row(page, 'Operations Argument').click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Operations' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await dialog(page).getByTestId('module-name').fill('Platform');
  await dialog(page).getByTestId('module-confirm').click();
  await expect(status(page)).toHaveText('Module Platform added.');
  // Inside it.
  await row(page, /^Platform/).click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Case Explorer: Platform' });
  const inside = menu.getByRole('menuitem', { name: 'New Module Inside…' });
  await expect(inside).not.toHaveAttribute('aria-disabled', 'true');
  await inside.click({ force: true });
  await expect(dialog(page).getByRole('heading')).toHaveText('New module in Platform');
  await dialog(page).getByTestId('module-name').fill('Chassis');
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module Chassis added inside Platform.');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(row(page, /^Platform/)).toContainText('Modules');
  // Chassis is shown; Platform has no argument now: its row shows its architecture view.
  const chassis = await shown(page);
  await row(page, /^Platform/).click();
  await expect.poll(() => architecture(page)).toBe(true);
  expect(await shown(page)).not.toBe(chassis);
  // Two undos take both back: Platform's argument view again, then none.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Chassis/)).toHaveCount(0);
  await expect(row(page, /^Platform/)).toContainText('Argument');
  await expect.poll(() => architecture(page)).toBe(false);
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Platform/)).toHaveCount(0);
});

test('a module is not made inside a module that holds an argument: the item says why', async ({ page }) => {
  await opened(page, NESTED);
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Case Explorer: Vehicle' });
  const inside = menu.getByRole('menuitem', { name: /^New Module Inside…/ });
  await expect(inside).toHaveAttribute('aria-disabled', 'true');
  await expect(inside).toHaveText('New Module Inside…');
  await inside.click({ force: true });
  await expect((await menuReason(inside)).shown).toHaveText('Holds an argument');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  expect(await revision(page)).toBe(1);
});

test('a file that mixes them is drawn as it is, says SACM-PKG-001, and takes neither a node nor a module there', async ({ page }) => {
  await opened(page, MIXED);
  await expect(row(page, /^System (Modules|Argument and modules)$/)).toContainText('Argument and modules');
  // Its argument view opens, with its own goals.
  await row(page, /^System (Modules|Argument and modules)$/).click();
  await expect.poll(() => shown(page)).toBe('pkg_system');
  const ids = (await hook(page)).diagram!.diagram.nodes.map((node) => node.id).sort();
  expect(ids).toEqual(['SG1', 'SG2']);
  // The problem list says libSACM's SACM-PKG-001.
  await page.getByTestId('problem-counts').getByRole('button').click();
  const problems = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(problems.filter({ hasText: 'A package holds an element SACM 2.3 does not allow in it.' })).not.toHaveCount(0);

  // A node under its goal is not offered.
  const menu = await menuOf(page, 'SG1');
  await expect(menu.getByRole('menuitem', { name: /^Add (Goal|Strategy|Solution|Context)/ })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  // Nor on its canvas: no menu opens, and the status says why (AF-EDIT-086).
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 30, box.y + box.height / 2, { button: 'right' });
  await expect(status(page)).toHaveText(
    'Nothing changed. The module holds other modules, so it holds no element of its own: add it in one of those modules.',
  );
  await expect(page.getByRole('menu')).toHaveCount(0);

  // A module beside Braking would go into System: refused on the name field (AF-EDIT-087).
  await row(page, 'Braking Argument').click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Braking' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await dialog(page).getByTestId('module-name').fill('Steering');
  await dialog(page).getByTestId('module-confirm').click();
  await expect(dialog(page)).toContainText('The module it would go into holds an argument, so it holds no other module.');
  await expect(dialog(page)).toBeVisible();
  expect(await revision(page)).toBe(1);
});
