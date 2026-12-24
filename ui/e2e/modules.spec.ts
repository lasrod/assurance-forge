// A module added, renamed and removed from the Case Explorer (W57 to W59 of
// the mapping record; M2 of the modular plan): each one undo step, with
// their refusals said on the name field and on the menu.

import { expect, test, type Page } from '@playwright/test';
import { menuReason } from './patterns';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const status = (page: Page) => page.getByTestId('status');
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const dialog = (page: Page) => page.getByRole('dialog');

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** The module each away element names, as drawn. */
async function awayModules(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.flatMap((node) => (node.away ? [node.away.label.map((line) => line.text).join(' ')] : []));
}

test('a new module is added beside the one shown, shown empty, and taken back by one undo', async ({ page }) => {
  await opened(page);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Case Explorer: Vehicle' });
  await expect(menu.getByRole('menuitem').locator('[slot="label"]')).toHaveText(['New Module…', 'New Module Inside…', 'New Contract Module…', 'New Glossary…', 'Rename Module…', 'Remove Module']);
  await menu.getByRole('menuitem', { name: 'New Module…' }).click();
  // A name no module has, ready to type over.
  const name = dialog(page).getByTestId('module-name');
  await expect(name).toHaveValue('New module');
  await expect(name).toBeFocused();
  // Typed over the name, which is selected; the space around it is trimmed.
  await page.keyboard.type('  Steering ');
  await expect(name).toHaveValue('  Steering ');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Module Steering added.');
  // The row it was chosen from has the focus again (#1242).
  await expect(row(page, 'Vehicle Argument')).toBeFocused();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  // Shown, and selected in the Case Explorer: it draws nothing.
  await expect(row(page, /^Steering/)).toHaveAttribute('aria-selected', 'true');
  await expect.poll(() => shown(page)).not.toBe('pkg_vehicle');
  expect(await shown(page)).not.toBeNull();
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(0);
  // After the vehicle module's sibling, in the case package.
  const rows = await explorer(page).getByRole('treeitem').allTextContents();
  expect(rows.findIndex((text) => text.startsWith('Steering'))).toBeGreaterThan(rows.findIndex((text) => text.startsWith('Braking')));
  const steering = await shown(page);

  // A Goal added from its empty canvas goes into it (W9).
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, { button: 'right' });
  await page.getByRole('menu', { name: 'Add' }).getByRole('menuitem', { name: /^Add Goal/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(1);
  expect(await shown(page)).toBe(steering);
  await expect(row(page, /^Steering/)).toContainText('Argument');

  // One undo takes the Goal back, another the module; the whole case is shown.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(0);
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Steering/)).toHaveCount(0);
  await expect.poll(() => shown(page)).toBeNull();
});

test('a module is renamed, the away elements follow, and a name another module has is refused on the field', async ({ page }) => {
  await opened(page);
  expect(new Set(await awayModules(page))).toEqual(new Set(['Braking', 'BrakingInterface']));
  await row(page, 'Braking Argument').click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Braking' }).getByRole('menuitem', { name: 'Rename Module…' }).click();
  const name = dialog(page).getByTestId('module-name');
  await expect(name).toHaveValue('Braking');
  // Another module's name, then another's id: refused, and the dialog stays.
  for (const taken of ['Vehicle', 'api_braking']) {
    await name.fill(taken);
    await dialog(page).getByTestId('module-confirm').click();
    await expect(dialog(page)).toContainText('Another module of this case has that name, or that identifier.');
    await expect(dialog(page)).toBeVisible();
  }
  expect((await hook(page))?.revision).toBe(1);
  await name.fill('Brakes');
  await name.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Module renamed to Brakes.');
  await expect(row(page, /^Brakes/)).toHaveCount(1);
  // The row it was chosen from has the focus again (#1242).
  await expect(row(page, /^Brakes/)).toBeFocused();
  // The module identifier is read at every revision (MX5): the away elements say it.
  await expect.poll(async () => new Set(await awayModules(page))).toEqual(new Set(['Brakes', 'BrakingInterface']));

  // One undo takes the name back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, 'Braking Argument')).toHaveCount(1);
  await expect(row(page, /^Brakes/)).toHaveCount(0);
});

test('only an empty module is removed; the menu says why another is not', async ({ page }) => {
  await opened(page);
  // A module that holds its argument: the item is there, unavailable, with why.
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  const vehicle = page.getByRole('menu', { name: 'Case Explorer: Vehicle' });
  const remove = vehicle.getByRole('menuitem', { name: /^Remove Module/ });
  await expect(remove).toHaveAttribute('aria-disabled', 'true');
  await expect(remove.locator('[slot="label"]')).toHaveText('Remove Module');
  await remove.click({ force: true });
  await expect((await menuReason(remove)).shown).toHaveText('Not empty');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  expect((await hook(page))?.revision).toBe(1);

  // A new module from the file's row, opened from the keyboard.
  await row(page, /modular/).click();
  await row(page, /modular/).press('Shift+F10');
  await page.getByRole('menu', { name: /^Case Explorer:/ }).getByRole('menuitem', { name: 'New Module…' }).click();
  await dialog(page).getByTestId('module-name').fill('Spare');
  await dialog(page).getByTestId('module-confirm').click();
  await expect(status(page)).toHaveText('Module Spare added.');
  await expect.poll(() => shown(page)).not.toBeNull();

  // Removed while shown: the whole case is shown.
  await row(page, /^Spare/).click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Spare' }).getByRole('menuitem', { name: 'Remove Module' }).click();
  await expect(status(page)).toHaveText('Module Spare removed.');
  await expect(row(page, /^Spare/)).toHaveCount(0);
  await expect.poll(() => shown(page)).toBeNull();
  expect((await hook(page))?.revision).toBe(3);

  // One undo brings it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Spare/)).toHaveCount(1);
});

test('the module commands are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const tree = page.getByRole('tree', { name: 'ケースエクスプローラー' });
  await tree.getByRole('treeitem', { name: 'Braking 論証' }).click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'ケースエクスプローラー: Braking' });
  await expect(menu.getByRole('menuitem').locator('[slot="label"]')).toHaveText(['新しいモジュール…', '中に新しいモジュール…', '新しい契約モジュール…', '新しい用語集…', 'モジュール名を変更…', 'モジュールを削除']);
  await expect(menu.getByRole('menuitem', { name: '中に新しいモジュール…' })).toHaveAccessibleDescription('論証があります');
  await expect(menu.getByRole('menuitem', { name: 'モジュールを削除' })).toHaveAccessibleDescription('空ではありません');
  await menu.getByRole('menuitem', { name: '新しいモジュール…', exact: true }).click();
  const name = dialog(page).getByTestId('module-name');
  await expect(name).toHaveValue('新しいモジュール');
  await name.fill('');
  await expect(dialog(page).getByTestId('module-confirm')).toHaveAttribute('aria-disabled', 'true');
  await expect(dialog(page).getByTestId('module-confirm')).toHaveAccessibleDescription('名前を入力');
  await name.fill('操舵');
  await name.press('Enter');
  await expect(status(page)).toHaveText('モジュール 操舵 を追加しました。');
});
