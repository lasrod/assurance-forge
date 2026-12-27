// Move to Module… on a node (W105 of the mapping record, #1359): unavailable,
// checking, until the core answers, then offered or saying why not; the
// case's modules in a select, each that cannot take the node unavailable
// with its reason; the node and what is under it only
// through it moved in one undo step, by the pointer or the keyboard, the
// focus back on the canvas; the status, Element Properties' Module row and
// the module diagrams then name its new module.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { wholeCase } from './wholeCase';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const SAMPLE = 'modular-public.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const host = (page: Page) => page.locator('.af-canvas-host');
const status = (page: Page) => page.getByTestId('status');
const menu = (page: Page) => page.getByRole('menu');
const dialog = (page: Page) => page.getByRole('dialog');
const moduleField = (page: Page) => dialog(page).getByTestId('move-module-select').getByRole('button');
const options = (page: Page) => page.getByRole('listbox').getByRole('option');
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

/** Each option's text, and whether it is unavailable. */
async function optionStates(page: Page) {
  const states: [string, boolean][] = [];
  for (const option of await options(page).all()) states.push([(await option.innerText()).replace(/\s+/g, ' ').trim(), (await option.getAttribute('aria-disabled')) === 'true']);
  return states;
}

test('the modules are listed, each that cannot take the node with its reason; the node and what is under it only through it move in one undo step', async ({ page }) => {
  await opened(page);
  const item = (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Move to Module…' });
  // Offered once the core has answered: unavailable, checking, until then.
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  await item.click();
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByRole('heading')).toContainText('Move BG2 to a module');
  // The one that can take it is chosen first; what moves is named.
  await expect(moduleField(page)).toContainText('Steering');
  await expect(dialog(page).getByTestId('move-module-count')).toHaveText('BG2 and BSn1 are moved');
  // Read with the field, not as a live region.
  await expect(moduleField(page)).toHaveAccessibleDescription(/BG2 and BSn1 are moved/);
  await expect(dialog(page).locator('[aria-live], [role="status"]').filter({ hasText: 'are moved' })).toHaveCount(0);
  // Vehicle cites it (R22), Braking holds it: neither can be chosen, each says why.
  await moduleField(page).click();
  expect(await optionStates(page)).toEqual([
    ['Vehicle Away element BG2 would cite its own module', true],
    ['Braking It is in this module', true],
    ['Steering', false],
  ]);
  await options(page).filter({ hasText: 'Steering' }).click();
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
  // The select has the focus, on Steering. Enter opens its list, as a
  // select-only combobox does; the arrows move: Braking, where it is, can
  // be reached and read but not chosen; Enter chooses Steering and closes
  // the list; Tab reaches Move, and Enter moves.
  await expect(moduleField(page)).toBeFocused();
  await expect(moduleField(page)).toContainText('Steering');
  await page.keyboard.press('Enter');
  await expect(options(page)).toHaveCount(3);
  expect(await revision(page)).toBe(1);
  await page.keyboard.press('ArrowUp');
  await expect(options(page).nth(1)).toBeFocused();
  await expect(options(page).nth(1)).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Enter');
  await expect(options(page)).toHaveCount(3);
  await page.keyboard.press('ArrowDown');
  await expect(options(page).nth(2)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(options(page)).toHaveCount(0);
  await expect(moduleField(page)).toContainText('Steering');
  await expect(moduleField(page)).toBeFocused();
  expect(await revision(page)).toBe(1);
  // Tab goes on to Cancel, then Move.
  await page.keyboard.press('Tab');
  await expect(dialog(page).getByRole('button', { name: 'Cancel' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(confirm(page)).toBeFocused();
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
  await expect(dialog(page).getByTestId('move-module-count')).toHaveText('BG2、BSn1 が移動します');
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toContainText('モジュール Steering へ移動しました。');
});

test('a public node: the menu item is unavailable and says why', async ({ page }) => {
  await opened(page);
  const item = (await menuOf(page, 'BG1')).getByRole('menuitem', { name: 'Move to Module…' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('It, or an element under it, is public');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toHaveCount(0);
  expect(await revision(page)).toBe(1);
});

test('the item is unavailable, checking, until the core answers, then offered in place', async ({ page }) => {
  // The core's answer of the module targets held back until released.
  await page.addInitScript(() => {
    const held: (() => void)[] = [];
    const slow = window as unknown as { __hold?: boolean; __release?: () => void };
    slow.__release = () => {
      slow.__hold = false;
      for (const run of held.splice(0)) run();
    };
    const described = Object.getOwnPropertyDescriptor(Worker.prototype, 'onmessage')!;
    Object.defineProperty(Worker.prototype, 'onmessage', {
      configurable: true,
      get() {
        return described.get!.call(this);
      },
      set(listener: ((event: MessageEvent) => void) | null) {
        described.set!.call(
          this,
          listener &&
            ((event: MessageEvent) => {
              let text = '';
              try {
                text = JSON.stringify(event.data);
              } catch {
                text = '';
              }
              if (slow.__hold && text.includes('nodes') && text.includes('modules') && text.includes('from')) held.push(() => listener(event));
              else listener(event);
            }),
        );
      },
    });
  });
  await opened(page);
  await page.evaluate(() => {
    (window as unknown as { __hold?: boolean }).__hold = true;
  });
  const item = (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Move to Module…' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Checking…');
  await page.evaluate(() => (window as unknown as { __release: () => void }).__release());
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  await item.click();
  await expect(dialog(page)).toBeVisible();
});

test('the dialog, its list closed, has no WCAG violation axe finds', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Move to Module…' }).click();
  await expect(dialog(page)).toBeVisible();
  await expect(options(page)).toHaveCount(0);
  await page.addScriptTag({ path: AXE });
  const violations = await page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: string, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const result = await axe.run('[role="dialog"]', { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
  expect(violations).toEqual([]);
});

test('a module that draws another module’s goal offers a goal of its own, once', async ({ page }) => {
  await opened(page);
  await explorer(page).getByRole('treeitem', { name: 'Braking Argument', exact: true }).click({ button: 'right' });
  await menu(page).getByRole('menuitem', { name: 'New Module…' }).click();
  await page.keyboard.type('Environment');
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module Environment added.');
  await wholeCase(page);
  await (await menuOf(page, 'BC1')).getByRole('menuitem', { name: 'Move to Module…' }).click();
  await moduleField(page).click();
  await options(page).filter({ hasText: 'Environment' }).click();
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();

  // Environment draws the Context, and Braking's top Goal as Braking's (A6).
  await explorer(page).getByRole('treeitem', { name: 'Environment Argument', exact: true }).click();
  await expect.poll(async () => (await drawn(page)).sort()).toEqual(['BC1', 'BG1']);
  expect((await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'BG1')!.package).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();

  // The empty canvas offers the module's first Goal, and no second one.
  const corner = async () => {
    const box = (await canvas(page).boundingBox())!;
    await page.mouse.click(box.x + 8, box.y + 8, { button: 'right' });
    await expect(menu(page)).toBeVisible();
  };
  const addGoal = menu(page).getByRole('menuitem', { name: /^Add Goal/ });
  await corner();
  await addGoal.click();
  await expect.poll(async () => (await drawn(page)).length).toBe(3);
  const own = (await hook(page)).diagram!.diagram.nodes.filter((node) => node.kind === 'goal' && node.package === null);
  expect(own).toHaveLength(1);
  await corner();
  await expect(menu(page).getByRole('menuitem', { name: 'New Module…' })).toBeVisible();
  await expect(addGoal).toHaveCount(0);
});

test('a move that leaves away elements citing what is not public names them and asks first (#1771)', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Move to Module…' }).click();
  await expect(dialog(page)).toBeVisible();
  await moduleField(page).click();
  await options(page).filter({ hasText: 'Braking' }).click();
  await confirm(page).click();
  // Beside the button, by its sentence; the focus starts on what keeps things as they are.
  const asked = page.getByRole('dialog', { name: /^After the move, these away elements cite what is not public: \S+ \(Vehicle\)\.$/ });
  await expect(asked).toBeVisible();
  await expect(asked.getByRole('button', { name: 'Do not move' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(asked).toBeHidden();
  await expect(confirm(page)).toBeFocused();
  expect(await revision(page)).toBe(1);

  // Escape keeps the dialog too; confirmed, it moves in one step.
  await confirm(page).click();
  await expect(asked).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(asked).toBeHidden();
  await expect(confirm(page)).toBeFocused();
  await confirm(page).click();
  await asked.getByRole('button', { name: 'Move anyway' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(dialog(page)).toHaveCount(0);
  await expect(host(page)).toBeFocused();
});
