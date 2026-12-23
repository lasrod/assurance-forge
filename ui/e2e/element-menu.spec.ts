// The menu bar's Element menu (#1453, MB2 of docs/architecture/menu-bar.md): the
// selection's menu, the same items as its context menu, asked of the core
// when it opens. With nothing selected it leads to a module or a pattern,
// not to a second top goal, and so does the empty canvas's menu. F10 takes
// the keyboard to the menu bar.

import { expect, test, type Locator, type Page } from '@playwright/test';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const bar = (page: Page) => page.getByRole('menubar');

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** A node's centre on the page. */
async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

/** The names of a menu's own items and submenus, in order, without their notes. */
async function names(menu: Locator) {
  const items = menu.locator(':scope [role="menuitem"], :scope [role="menuitemcheckbox"], :scope [role="menuitemradio"]');
  return (await items.allInnerTexts()).map((text) => text.split('\n')[0].trim());
}

async function openElement(page: Page) {
  await bar(page).getByRole('menuitem', { name: 'Element' }).click();
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  // Asked of the core: Checking… until it answers.
  await expect(menu.getByRole('menuitem', { name: 'Checking…' })).toHaveCount(0);
  return menu;
}

test('Element lists what a Goal’s context menu lists, and a choice there does what it does', async ({ page }) => {
  await opened(page);
  const at = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const context = page.getByRole('menu');
  // Its whole menu: Select Line comes with the first answer, Move… once the menu is drawn.
  await expect(context.getByRole('menuitem', { name: 'Remove' })).toBeVisible();
  const fromContext = await names(context);
  await page.keyboard.press('Escape');
  await expect(context).toHaveCount(0);

  const element = await openElement(page);
  await expect.poll(() => names(element)).toEqual(fromContext);

  const before = (await hook(page)).diagram!.diagram.nodes.length;
  await element.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.length).toBe(before + 1);
});

test('with nothing selected, Element and the canvas lead to a module or a pattern, not a second top goal', async ({ page }) => {
  await opened(page);
  // The empty canvas, in its top-left corner, where no node is.
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 8, box.y + 8);
  await expect.poll(async () => (await hook(page)).selected ?? null).toBeNull();

  const element = await openElement(page);
  await expect.poll(() => names(element)).toEqual(['Use pattern…', 'New Module…']);
  await page.keyboard.press('Escape');

  await page.mouse.click(box.x + 8, box.y + 8, { button: 'right' });
  const context = page.getByRole('menu');
  await expect.poll(() => names(context)).toEqual(['Use pattern…', 'New Module…']);
  await context.getByRole('menuitem', { name: 'New Module…' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
});

test('F10 takes the keyboard to the menu bar, and the arrows reach Element', async ({ page }) => {
  await opened(page);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('F10');
  await expect(bar(page).getByRole('menuitem', { name: 'File' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(bar(page).getByRole('menuitem', { name: 'Element' })).toBeFocused();
});

test('Element is 要素 in Japanese, and says why while nothing is open', async ({ page }) => {
  await page.goto('/?lang=ja');
  const title = bar(page).getByRole('menuitem', { name: '要素' });
  await expect(title).toBeVisible();
  await title.click();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'ここで行える操作はありません' })).toBeVisible();
});

test('by keyboard, Element’s first item takes focus once the core answers, and a move from it keeps the canvas’s keys', async ({ page }) => {
  await opened(page);
  const at = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(at.x, at.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await page.keyboard.press('F10');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowDown');
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem', { name: 'Add Goal' })).toBeFocused();
  await menu.getByRole('menuitem', { name: 'Move…' }).click();
  // The canvas has the keys again: Escape there cancels the move.
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

test('Escape on a menu title gives focus back to where F10 took it from', async ({ page }) => {
  await opened(page);
  const host = page.locator('.af-canvas-host');
  await host.focus();
  await page.keyboard.press('F10');
  await expect(bar(page).getByRole('menuitem', { name: 'File' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(host).toBeFocused();
});

test('in Japanese, a title’s and an item’s English letter reaches it: ファイル(F), レビュー(R), 保存(S)', async ({ page }) => {
  await opened(page, '&lang=ja');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('F10');
  await expect(bar(page).getByRole('menuitem', { name: 'ファイル' })).toBeFocused();
  await page.keyboard.press('r');
  await expect(bar(page).getByRole('menuitem', { name: 'レビュー' })).toBeFocused();
  await page.keyboard.press('f');
  await expect(bar(page).getByRole('menuitem', { name: 'ファイル' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menu').getByRole('menuitem').first()).toBeFocused();
  await page.keyboard.press('s');
  await expect(page.getByRole('menu').getByRole('menuitem', { name: '保存', exact: true })).toBeFocused();
});
