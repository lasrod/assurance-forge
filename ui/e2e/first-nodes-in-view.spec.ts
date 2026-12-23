// The first nodes of a diagram are placed in view (#765): an empty module
// or contract module is fitted to what is first added, as an existing
// module is when it is opened, and a node added out of view is brought in
// no further than it must be, so the rest of a small diagram stays in view,
// in a new case too. An edit in a view that already holds nodes, or in one
// an edit emptied, is no fit: the node it was asked on stays where it was
// while what it adds is in view.

import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wait } from './waits';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const revision = async (page: Page) => (await hook(page))?.revision;
const awayRows = (page: Page) => dialog(page).getByTestId('away-elements').getByRole('grid').locator('tbody [role="row"]');

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/**
 * The identifiers of the nodes drawn wholly or partly outside the canvas:
 * none when every node is in view.
 */
async function outOfView(page: Page, only?: string): Promise<string[]> {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  if (!diagram || !viewport) return ['(nothing drawn)'];
  return diagram.diagram.nodes
    .filter((node) => only === undefined || node.id === only)
    .filter(({ bounds }) => {
      const left = bounds.x * viewport.scale + viewport.offsetX;
      const top = bounds.y * viewport.scale + viewport.offsetY;
      return left < 0 || top < 0 || left + bounds.width * viewport.scale > box.width || top + bounds.height * viewport.scale > box.height;
    })
    .map((node) => node.text.find((line) => line.role === 'identifier')?.text ?? node.id);
}

/** A node's place on the page, from the diagram as drawn. */
async function placeOf(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return { x: box.x + bounds.x * view.scale + view.offsetX, y: box.y + bounds.y * view.scale + view.offsetY, scale: view.scale };
}

/** Whether the diagram is drawn centred on the canvas, as a file opened with it is fitted. */
async function centred(page: Page) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const { bounds } = diagram!.diagram;
  const x = (bounds.x + bounds.width / 2) * viewport!.scale + viewport!.offsetX;
  const y = (bounds.y + bounds.height / 2) * viewport!.scale + viewport!.offsetY;
  return Math.abs(x - box.width / 2) < 1 && Math.abs(y - box.height / 2) < 1;
}

/** The id of the node drawn with the identifier `identifier`. */
async function nodeId(page: Page, identifier: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.text.some((line) => line.role === 'identifier' && line.text === identifier))!.id;
}

/** Opens the menu of the node `id`, or of the empty canvas, by a right-click. */
async function menuOf(page: Page, id: string | null) {
  const box = (await canvas(page).boundingBox())!;
  if (id === null) {
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, { button: 'right' });
  } else {
    const place = await placeOf(page, id);
    const { diagram } = await hook(page);
    const bounds = diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    await page.mouse.click(place.x + (bounds.width * place.scale) / 2, place.y + (bounds.height * place.scale) / 2, { button: 'right' });
  }
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** Adds an away element of the braking module from the menu of `on`: an away goal or context under it. */
async function addAway(page: Page, on: string, item: 'Away Goal…' | 'Away Context…', identifier: string) {
  const menu = await menuOf(page, on);
  // Under Add ▸ (#1450).
  await (await subItem(menu, 'Add', item)).click();
  await dialog(page).getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ }).click();
  await page.getByRole('listbox').getByRole('option', { name: /^Braking/ }).click();
  await awayRows(page).filter({ hasText: identifier }).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
}

test('the first away goals of a new contract module are drawn in view', async ({ page }) => {
  await opened(page, 'contract.sacm.xmi');
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  await dialog(page).getByTestId('contract-module-participant-pkg_vehicle').check();
  await dialog(page).getByTestId('contract-module-participant-pkg_braking').check();
  await dialog(page).getByTestId('contract-module-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(0);

  // Its top away goal, from the empty canvas: in view, at 100%.
  const menu = await menuOf(page, null);
  await menu.getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await awayRows(page).filter({ hasText: 'G2' }).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(3);
  await expect.poll(() => outOfView(page)).toEqual([]);
  expect(await centred(page)).toBe(true);
  expect((await hook(page)).viewport!.scale).toBe(1);

  // An away goal and an away context under it: all three in view.
  const top = await nodeId(page, 'G2');
  await addAway(page, top, 'Away Goal…', 'BG1');
  await expect.poll(() => revision(page)).toBe(4);
  await expect.poll(() => outOfView(page)).toEqual([]);
  await addAway(page, top, 'Away Context…', 'BC1');
  await expect.poll(() => revision(page)).toBe(5);
  await expect.poll(() => outOfView(page)).toEqual([]);
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(3);
});

test('the first goal of a new module, and what is added under it, are drawn in view', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Vehicle' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await dialog(page).getByTestId('module-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(0);

  // A Goal from the empty canvas: in view, at 100%.
  await (await menuOf(page, null)).getByRole('menuitem', { name: /^Add Goal/ }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect.poll(() => outOfView(page)).toEqual([]);
  expect(await centred(page)).toBe(true);
  expect((await hook(page)).viewport!.scale).toBe(1);

  // A Strategy, then a Context, under it: each in view.
  const goal = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  await (await menuOf(page, goal)).getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(() => revision(page)).toBe(4);
  await expect.poll(() => outOfView(page)).toEqual([]);
  await (await menuOf(page, goal)).getByRole('menuitem', { name: 'Add Context' }).click();
  await expect.poll(() => revision(page)).toBe(5);
  await expect.poll(() => outOfView(page)).toEqual([]);

  // Undo to the empty module, and Redo: the view is kept, as for any edit,
  // and the Goal is in view again.
  for (let undo = 0; undo < 3; undo += 1) await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(0);
  const emptied = (await hook(page)).viewport!;
  await page.keyboard.press('ControlOrMeta+y');
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(1);
  await expect.poll(() => outOfView(page)).toEqual([]);
  expect((await hook(page)).viewport).toEqual(emptied);
});

test('a view an edit emptied is no fit: Undo brings its nodes back into the view the user had', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Vehicle' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await dialog(page).getByTestId('module-confirm').click();
  await expect.poll(() => revision(page)).toBe(2);
  await (await menuOf(page, null)).getByRole('menuitem', { name: /^Add Goal/ }).click();
  await expect.poll(() => revision(page)).toBe(3);
  const goal = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  await expect.poll(async () => (await hook(page)).selected).toBe(goal);

  // The user zooms in on the Goal, then removes it: the module is empty.
  await page.getByRole('button', { name: 'Zoom in' }).click();
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeGreaterThan(1);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(0);
  const zoomed = (await hook(page)).viewport!;

  // Undo brings it back where it was, at the user's zoom: no fit.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(1);
  expect((await hook(page)).viewport).toEqual(zoomed);
  await expect.poll(() => outOfView(page)).toEqual([]);
});

test('the goal of a new case, and what is first added under it, are drawn in view', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(async () => (await hook(page))?.diagram?.diagram.nodes.length ?? null, { timeout: wait(15_000) }).toBe(1);
  await expect.poll(() => outOfView(page)).toEqual([]);
  const goal = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  await (await menuOf(page, goal)).getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(2);
  await expect.poll(() => outOfView(page)).toEqual([]);
  // A Context beside G1, out of view as it is added: brought in without
  // pushing G1 and the Strategy off the canvas.
  await (await menuOf(page, goal)).getByRole('menuitem', { name: 'Add Context' }).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(3);
  await expect.poll(() => outOfView(page)).toEqual([]);
});

test('an edit in a view that holds nodes keeps the view: no fit, the node asked on stays where it was', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  // The user zooms out, leaving room about the diagram for what is added,
  // and pans: the view is no fit.
  const fitted = (await hook(page)).viewport!;
  await page.getByRole('button', { name: 'Zoom out' }).click();
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeLessThan(fitted.scale);
  const zoomed = (await hook(page)).viewport!;
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(30, 20);
  await expect.poll(async () => (await hook(page)).viewport!.offsetY).toBeCloseTo(zoomed.offsetY - 20, 3);
  const before = await placeOf(page, 'cl_top');

  // A Goal under the top claim, which moves it in the layout, and a Context
  // of it: each lands in view, so neither moves the top claim on the screen
  // (one out of view would be brought in, moving the view no further than
  // it must).
  for (const [item, revisionAfter] of [
    ['Add Goal', 2],
    ['Add Context', 3],
  ] as const) {
    await (await menuOf(page, 'cl_top')).getByRole('menuitem', { name: item }).click();
    await expect.poll(() => revision(page)).toBe(revisionAfter);
    const added = (await hook(page)).selected!;
    expect(await outOfView(page, added)).toEqual([]);
    const after = await placeOf(page, 'cl_top');
    expect(after.scale).toBe(before.scale);
    expect(Math.abs(after.x - before.x)).toBeLessThan(1);
    expect(Math.abs(after.y - before.y)).toBeLessThan(1);
  }
});
