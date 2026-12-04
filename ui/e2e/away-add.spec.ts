// An away goal, assumption or justification added from a node's menu (W60
// to W63 of the mapping record; M3 of the modular plan): a module, then an
// element of it; one undo step; its texts shown, not edited, with Open in
// module; and a removal refused naming the away elements that cite it.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const nodes = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.length;

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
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
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The away element added: its kind, the identifier it repeats and its module, as drawn. */
async function addedAway(page: Page) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((candidate) => candidate.id === state.selected)!;
  return [node.kind, node.text.find((line) => line.role === 'identifier')?.text ?? null, node.away?.label.map((line) => line.text).join(' ') ?? null];
}

test('an away goal is added under a goal from a module and an element of it, read-only, opened in its module, and taken back by one undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const before = await nodes(page);
  const menu = await menuOf(page, 'G1');
  // The away kinds follow the kinds, each opening the dialog.
  await expect(menu.getByRole('menuitem', { name: /^Add Away/ })).toHaveText(['Add Away Goal…', 'Add Away Assumption…', 'Add Away Justification…']);
  await menu.getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away goal under G1');
  // The other module, with the goals an away goal may cite: not the interface's citation.
  const modules = dialog(page).getByTestId('away-modules').getByRole('option');
  await expect(modules).toHaveCount(1);
  await expect(modules.first()).toContainText('Braking');
  const elements = dialog(page).getByTestId('away-elements').getByRole('option');
  await expect(elements).toHaveCount(2);
  await expect(elements.nth(0)).toContainText('BG1');
  await expect(elements.nth(1)).toContainText('BG2');
  await expect(elements.nth(1)).toContainText('Emergency braking stops the vehicle');
  // Support or context, chosen: support first.
  const asContext = dialog(page).getByTestId('away-as-context');
  await expect(asContext).not.toBeChecked();
  await expect(asContext).toBeEnabled();
  await elements.nth(1).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Goal BG2 of module Braking added.');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  expect(await nodes(page)).toBe(before + 1);
  expect(await addedAway(page)).toEqual(['goal', 'BG2', 'Braking']);

  // Its texts are the cited goal's: shown, not edited (W62).
  await expect(page.getByTestId('element-identifier')).toHaveValue('BG2');
  await expect(page.getByTestId('element-identifier')).toHaveAttribute('readonly', '');
  await expect(page.getByTestId('element-statement')).toHaveAttribute('readonly', '');
  await expect(page.getByTestId('element-undeveloped')).toHaveCount(0);
  await expect(page.getByTestId('element-away-module')).toHaveText('Braking');
  await page.getByTestId('element-identifier').click();
  await page.keyboard.type('X1');
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('element-identifier')).toHaveValue('BG2');
  expect((await hook(page)).revision).toBe(2);

  // Nothing is added under it (W61): its menu adds only what challenges it.
  const awayMenu = await menuOf(page, (await hook(page)).selected!);
  await expect(awayMenu.getByRole('menuitem', { name: /^Add / })).toHaveText(['Add Counter Goal', 'Add Counter Evidence']);
  await page.keyboard.press('Escape');

  // Open in module: the package that holds the cited goal, with it selected.
  await page.getByTestId('element-away-open').click();
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).selected).toBe('BG2');

  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /modular/ }).click();
  await expect.poll(() => shown(page)).toBeNull();
  expect(await nodes(page)).toBe(before);
});

test('an away goal may be joined as context, and an away assumption is joined as one', async ({ page }) => {
  await opened(page, '&theme=dark&lang=en');
  const before = await nodes(page);
  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await dialog(page).getByTestId('away-as-context').check();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('Away Goal BG1 of module Braking added.');
  const context = await hook(page);
  const added = context.selected!;
  expect(context.diagram!.diagram.edges.some((edge) => edge.kind === 'inContextOf' && edge.from === 'G1' && edge.to === added)).toBe(true);

  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Add Away Assumption…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away assumption under G1');
  await expect(dialog(page).getByTestId('away-as-context')).toHaveCount(0);
  await expect(dialog(page).getByTestId('away-elements').getByRole('option')).toHaveText([/BA1/]);
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('Away Assumption BA1 of module Braking added.');
  expect(await addedAway(page)).toEqual(['assumption', 'BA1', 'Braking']);
  expect(await nodes(page)).toBe(before + 2);
});

test('a removal is refused while away elements cite what it would delete, naming them', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  await (await menuOf(page, 'BJ1')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toHaveText('Nothing changed. Away elements cite it or what goes with it: BJ1 (Vehicle), BJ1 (Vehicle). Remove them first.');
  expect((await hook(page)).revision).toBe(1);
});

test('an away element is added in Japanese', async ({ page }) => {
  await opened(page, '&theme=light&lang=ja');
  const menu = await menuOf(page, 'G1');
  await expect(menu.getByRole('menuitem', { name: /^外部/ })).toHaveText(['外部ゴールを追加…', '外部仮定を追加…', '外部正当化を追加…']);
  await menu.getByRole('menuitem', { name: '外部正当化を追加…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('G1 の下に外部正当化を追加');
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('モジュール Braking の外部正当化 BJ1 を追加しました。');
  await expect(page.getByTestId('element-away-open')).toHaveText('モジュールで開く');
});
