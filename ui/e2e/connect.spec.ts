// Giving a node another parent from its menu (milestone 2, step 9): Connect
// to another parent… starts choosing a place, as Move… does; a click on a
// place, or its menu, adds a line there and keeps every line the node had.
// GSN v3 §1:2.2.2: one element can have multiple parents.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const banner = (page: Page) => page.locator('.af-move-banner');

async function opened(page: Page, language = 'en') {
  await page.goto(`/?sample=${SAMPLE}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** A node's centre on the page, from the diagram as drawn. */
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

async function menuOf(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

async function click(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y);
}

/** The nodes the diagram draws `id` under, sorted. */
async function parents(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.edges
    .filter((edge) => edge.to === id && edge.kind !== 'challenge')
    .map((edge) => edge.from)
    .sort();
}

async function startConnect(page: Page, id: string, item = 'Connect to another parent…') {
  const menu = await menuOf(page, id);
  await menu.getByRole('menuitem', { name: item }).click();
  await expect(banner(page)).toBeVisible();
}

test('Connect… then a click on a goal puts the node under it too, and Undo takes it back', async ({ page }) => {
  await opened(page);
  expect(await parents(page, 'ev_2')).toEqual(['cl_sub_2']);
  await startConnect(page, 'ev_2');
  await expect(banner(page)).toContainText('Connecting ev_2: click its other parent.');
  // A connection goes under a node: no top level; the list is the keyboard's way (#1324).
  await expect(banner(page).getByRole('button')).toHaveText(['Choose from list…', 'Cancel connecting']);

  await click(page, 'cl_sub_1');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await parents(page, 'ev_2')).toEqual(['cl_sub_1', 'cl_sub_2']);
  await expect(status(page)).toHaveText('Solution ev_2 is now also under cl_sub_1.');
  await expect(banner(page)).toBeHidden();
  expect((await hook(page)).selected).toBe('ev_2');

  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await parents(page, 'ev_2')).toEqual(['cl_sub_2']);
});

test('a context is connected to a second goal by a context line', async ({ page }) => {
  await opened(page);
  await startConnect(page, 'ctx_1');
  await click(page, 'cl_sub_1');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  const { diagram } = await hook(page);
  const lines = diagram!.diagram.edges.filter((edge) => edge.to === 'ctx_1').map((edge) => `${edge.from}:${edge.kind}`);
  expect(lines.sort()).toEqual(['cl_sub_1:inContextOf', 'cl_top:inContextOf']);
});

test('a click on a place the node cannot go says why and keeps the choice', async ({ page }) => {
  await opened(page);
  await startConnect(page, 'ev_2');
  await click(page, 'ar_1');
  await expect(status(page)).toHaveText('Nothing changed. In GSN a Strategy is supported only by Goals.');
  await expect(banner(page)).toBeVisible();
  await click(page, 'cl_sub_2');
  await expect(status(page)).toHaveText('Nothing changed. It is there already.');
  expect((await hook(page))?.revision).toBe(1);
  expect(await parents(page, 'ev_2')).toEqual(['cl_sub_2']);
});

test('the menu of a place connects the node there; Cancel and Escape give it up', async ({ page }) => {
  await opened(page);
  await startConnect(page, 'ev_2');
  let menu = await menuOf(page, 'ar_1');
  await expect(menu.getByRole('menuitem')).toHaveText([/^Cancel connecting/]);
  await page.keyboard.press('Escape');
  await expect(banner(page)).toBeVisible();
  await banner(page).getByRole('button', { name: 'Cancel connecting' }).click();
  await expect(banner(page)).toBeHidden();

  await startConnect(page, 'ev_2');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Escape');
  await expect(banner(page)).toBeHidden();

  await startConnect(page, 'ev_2');
  menu = await menuOf(page, 'cl_top');
  await expect(menu.getByRole('menuitem')).toHaveText([/^Connect ev_2 here/, /^Cancel connecting/]);
  await menu.getByRole('menuitem', { name: 'Connect ev_2 here' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await parents(page, 'ev_2')).toEqual(['cl_sub_2', 'cl_top']);
});

test('a Strategy, and a Goal under nothing, are not offered it; a node joined as GSN does not allow says why', async ({ page }) => {
  await opened(page);
  for (const id of ['ar_1', 'cl_top']) {
    const menu = await menuOf(page, id);
    await expect(menu.getByRole('menuitem', { name: 'Move…' })).toBeVisible();
    await expect(menu.getByRole('menuitem', { name: 'Connect to another parent…' })).toHaveCount(0);
    // A Goal under nothing is offered its first parent instead (#1324); a Strategy is not.
    await expect(menu.getByRole('menuitem', { name: 'Connect to Parent…' })).toHaveCount(id === 'cl_top' ? 1 : 0);
    await page.keyboard.press('Escape');
  }
  // An Assumption joined by a support line: its line is not copied.
  await startConnectRefused(page, 'cl_assumption_1');
  await expect(status(page)).toHaveText(/^Nothing changed\. It challenges several things, shares a challenge, challenges while supported/);
  await expect(banner(page)).toBeHidden();
  expect((await hook(page))?.revision).toBe(1);
});

async function startConnectRefused(page: Page, id: string) {
  const menu = await menuOf(page, id);
  await menu.getByRole('menuitem', { name: 'Connect to another parent…' }).click();
}

test('the connection is worded in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await startConnect(page, 'ev_2', '別の親にもつなぐ…');
  await expect(banner(page)).toContainText('ev_2 をつないでいます: もう一つの親をクリックしてください。');
  await click(page, 'cl_sub_1');
  await expect(status(page)).toContainText('の下にもつながりました');
});

test('the Argument Navigator lists a node under each parent; its other rows select it', async ({ page }) => {
  await page.goto('/?sample=review-packets.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  // C2 is context of G2 and G3: its own row, and a reference under G3.
  const rows = navigator.getByRole('treeitem', { name: /\bC2\b/ });
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(1)).toContainText('also here');
  await rows.nth(1).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('C2');
  // A connection to a leaf adds a row under it, and opens it to show it.
  await startConnect(page, 'C2');
  await click(page, 'G8');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(rows).toHaveCount(3);
  await expect(rows.nth(2)).toBeVisible();
});
