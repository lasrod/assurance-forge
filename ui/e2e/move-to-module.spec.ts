// Move to Module… on a node (W105 of the mapping record, #1359): the case's
// modules listed as the away dialog lists them, each that cannot take the
// node unavailable with its reason; the node and what is under it only
// through it moved in one undo step, by the pointer or the keyboard, the
// focus back on the canvas; the status, Element Properties' Module row and
// the module diagrams then name its new module.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular-public.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const host = (page: Page) => page.locator('.af-canvas-host');
const status = (page: Page) => page.getByTestId('status');
const menu = (page: Page) => page.getByRole('menu');
const dialog = (page: Page) => page.getByRole('dialog');
const rows = (page: Page) => dialog(page).getByTestId('move-module-list').getByRole('grid').locator('tbody [role="row"]');
const confirm = (page: Page) => dialog(page).getByTestId('move-module-confirm');
const explorer = (page: Page) => page.getByRole('tree', { name: /^(Case Explorer|ケースエクスプローラー)$/ });
const moduleRow = (page: Page) => page.getByTestId('element-module');
const revision = async (page: Page) => (await hook(page))?.revision;
const drawn = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.map((node) => node.id);

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Opens a node's menu by a right-click on its centre, as drawn. */
async function menuOf(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  await expect(menu(page)).toBeVisible();
  return menu(page);
}

/** Makes `id` the canvas's active node with the arrow keys. */
async function walkTo(page: Page, id: string) {
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 60 && (await hook(page)).active !== id; step += 1) await page.keyboard.press('ArrowDown');
  expect((await hook(page)).active).toBe(id);
}

/** Each row's text: the module identifier, and the reason it cannot take the node. */
async function rowTexts(page: Page) {
  const texts: string[] = [];
  for (const row of await rows(page).all()) texts.push((await row.innerText()).replace(/\s+/g, ' ').trim());
  return texts;
}

test('the modules are listed, each that cannot take the node with its reason; the node and what is under it only through it move in one undo step', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Move to Module…' }).click();
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByRole('heading')).toHaveText('Move BG2 to a module');
  // Vehicle cites it (R27), Braking holds it: neither can take it.
  expect(await rowTexts(page)).toEqual(['Vehicle An away element would cite its own module', 'Braking It is in this module', 'Steering']);
  // The one that can is chosen first; the solution under BG2 alone moves with it.
  await expect(rows(page).nth(2)).toHaveAttribute('aria-selected', 'true');
  await expect(dialog(page).getByTestId('move-module-count')).toHaveText('BG2 and the element under it are moved');
  // A module that cannot take it: Move says why, and does nothing.
  await rows(page).nth(0).click();
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  await rows(page).nth(2).click();
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Goal BG2 and the element under it moved to module Steering.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(moduleRow(page)).toContainText('Steering');

  // The module diagrams: Braking keeps BG1, and draws BG2 under it only
  // as a node of Steering (A6), without its solution; Steering draws both.
  await explorer(page).getByRole('treeitem', { name: 'Braking Argument', exact: true }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_braking');
  await expect.poll(() => drawn(page)).toContain('BG1');
  expect(await drawn(page)).not.toContain('BSn1');
  const marked = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'BG2')!;
  expect(marked.package).toBe('pkg_steering');
  expect(marked.text.filter((line) => line.role === 'package').map((line) => line.text).join(' ')).toContain('Steering');
  await explorer(page).getByRole('treeitem', { name: 'Steering Argument', exact: true }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_steering');
  await expect.poll(() => drawn(page)).toEqual(expect.arrayContaining(['BG2', 'BSn1']));
  expect((await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'BG2')!.package).toBeNull();

  // One undo step takes it back.
  await page.keyboard.press('Control+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect.poll(() => drawn(page)).not.toContain('BSn1');
});

test('from the keyboard: Shift+F10, arrows choose, Enter moves and the focus is back on the node; Escape cancels', async ({ page }) => {
  await opened(page);
  await walkTo(page, 'BG2');
  await page.keyboard.press('Shift+F10');
  await expect(menu(page)).toBeVisible();
  const item = menu(page).getByRole('menuitem', { name: 'Move to Module…' });
  for (let step = 0; step < 30 && !(await item.evaluate((element) => element === document.activeElement)); step += 1) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeVisible();
  // Escape cancels: nothing changes, and the focus is back on the canvas.
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  expect(await revision(page)).toBe(1);

  await walkTo(page, 'BG2');
  await page.keyboard.press('Shift+F10');
  for (let step = 0; step < 30 && !(await item.evaluate((element) => element === document.activeElement)); step += 1) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeVisible();
  // The list has the focus; ↑ to Braking, where it is, then ↓ back to Steering, and Enter.
  await expect(rows(page).nth(2)).toHaveAttribute('aria-selected', 'true');
  const grid = dialog(page).getByTestId('move-module-list').getByRole('grid');
  await expect.poll(() => grid.evaluate((element) => element.contains(document.activeElement))).toBe(true);
  await page.keyboard.press('ArrowUp');
  await expect(rows(page).nth(1)).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).nth(2)).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('moved to module Steering');
  await expect(host(page)).toBeFocused();
  await expect.poll(async () => (await hook(page)).selected).toBe('BG2');
});

test('in Japanese: the menu item, the dialog and the status', async ({ page }) => {
  await opened(page, '&lang=ja');
  await (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'モジュールへ移動…' }).click();
  await expect(dialog(page)).toBeVisible();
  await rows(page).nth(2).click();
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toContainText('モジュール Steering へ移動しました。');
});
