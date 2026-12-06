// The public decorator (R26 and W67 of the mapping record; M7 of the modular
// plan, MX16 and MX6 c): set and cleared from a node's menu, drawn, said in
// Element Properties, taken back by one undo; not cleared while an away
// element cites it through the interface, the menu naming it; a removal
// listing the citation that goes with it; and, with an interface, the add-away
// dialog offering only what it publishes; the first public mark of a module
// with no interface asked first, and the last cleared sharing it again (MX16).

import { expect, test, type Page } from '@playwright/test';
import { consequence, menuReason, toggletipSaid } from './patterns';

const SAMPLE = 'modular-public.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.getByRole('tree', { name: /^(Case Explorer|ケースエクスプローラー)$/ });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const revision = async (page: Page) => (await hook(page)).revision;
const moduleField = (page: Page) => dialog(page).getByTestId('away-module').getByRole('button');
const rows = (page: Page) => dialog(page).getByTestId('away-elements').getByRole('grid').locator('tbody [role="row"]');
const listbox = (page: Page) => page.getByRole('listbox');

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Shows the module named `name`, chosen in the Case Explorer. */
async function showModule(page: Page, name: string, id: string) {
  // The module's row: its name, then its kind ("Braking Argument"), not its interface's.
  await explorer(page).getByRole('treeitem', { name: new RegExp(`^${name} `) }).click();
  await expect.poll(() => shown(page)).toBe(id);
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

/** Whether the node `id` is drawn with the public decorator. */
async function drawnPublic(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return node?.decorators.some((decorator) => decorator.type === 'public') ?? null;
}

test('a goal is made public from its menu, drawn and said so, cleared again, and taken back by one undo', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  expect(await drawnPublic(page, 'SG1')).toBe(false);
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Make public' }).click();
  // Steering had no interface: it has one now, and nothing cited of it is
  // affected, so nothing was asked (MX16).
  await expect(status(page)).toHaveText('SG1 made public: Steering now shares only its public elements.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  // Element Properties says it: its Public checkbox is ticked (UT8).
  await expect(page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' })).toBeChecked();
  // Cleared from the same item, now its other words.
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Clear the public mark' }).click();
  // The last mark of the interface the editor made: it goes too (MX16).
  await expect(status(page)).toHaveText('SG1 is no longer public: Steering shares all its elements again.');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
  await expect(page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' })).not.toBeChecked();
  // One undo step each.
  await page.keyboard.press('Control+z');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  await page.keyboard.press('Control+z');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
  await expect.poll(() => revision(page)).toBe(5);
});

test('the mark is not cleared while an away element cites it through the interface, and the menu names it', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Braking', 'pkg_braking');
  expect(await drawnPublic(page, 'BA1')).toBe(true);
  const item = (await menuOf(page, 'BA1')).getByRole('menuitem', { name: 'Clear the public mark' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Cited by BA1 (Vehicle)');
  await item.click({ force: true });
  await expect((await menuReason(item)).shown).toHaveText('Cited by BA1 (Vehicle)');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  expect(await revision(page)).toBe(1);
  // A goal that is not public is offered to be made so.
  await expect((await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Make public' })).toBeEnabled();
  await page.keyboard.press('Escape');
});

test('removing a public element lists the citation in its interface that goes with it', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await page.getByTestId('public-narrow-confirm').click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Remove' }).click();
  const asked = page.getByRole('alertdialog');
  await expect(asked).toBeVisible();
  await expect(asked.getByTestId('remove-publication')).toHaveText('Its citation in interface pkg_steering_interface: SSn1');
  // The interface made for it, left with nothing, goes too (MX16).
  await expect(asked.getByTestId('remove-shared-again')).toHaveText('The interface of Steering, left with nothing, goes too: Steering shares all its elements again');
  await asked.getByTestId('remove-confirm').click();
  await expect(asked).toBeHidden();
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === 'SSn1')).toBe(false);
});

test('the first public mark of a module with no interface asks first, naming the away elements it narrows', async ({ page }) => {
  // MX16 (decided 6 December 2026): Vehicle's away goal cites SG1, which
  // Steering would no longer publish once SSn1 is made public.
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  const asked = page.getByRole('alertdialog');
  await expect(asked).toBeVisible();
  await expect(asked).toContainText('Make SSn1 public?');
  await expect(asked).toContainText('Steering has no interface yet.');
  await expect(asked.getByTestId('public-narrow-list')).toHaveText('Goal SG1 (Vehicle)');
  // Cancelled: nothing made.
  await asked.getByRole('button', { name: 'Cancel' }).click();
  await expect(asked).toBeHidden();
  expect(await revision(page)).toBe(1);
  expect(await drawnPublic(page, 'SSn1')).toBe(false);
  // Confirmed: made, and said so.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await asked.getByTestId('public-narrow-confirm').click();
  await expect(asked).toBeHidden();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  await expect(status(page)).toHaveText('SSn1 made public: Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).');
  // Cleared again, Steering shares everything, and nothing is asked.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Clear the public mark' }).click();
  await expect(status(page)).toHaveText('SSn1 is no longer public: Steering shares all its elements again.');
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
  await expect(asked).toBeHidden();
});

test('with an interface, the add-away dialog offers only what it publishes, and says so', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await expect(moduleField(page)).toHaveAccessibleName(/Braking.*Module/);
  // BG1 is published; BG2 is not, so it is not listed.
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).nth(0)).toContainText('BG1');
  await expect(dialog(page).getByTestId('away-published-hint')).toHaveText('This module has an interface, so only the elements it publishes are listed.');
  // Steering has none: all its goals, and no word of an interface.
  await moduleField(page).click();
  await listbox(page).getByRole('option', { name: /^Steering/ }).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).nth(0)).toContainText('SG1');
  await expect(dialog(page).getByTestId('away-published-hint')).toHaveCount(0);
  await dialog(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();

  // Published, BG2 is offered too.
  await showModule(page, 'Braking', 'pkg_braking');
  await (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'BG2')).toBe(true);
  await showModule(page, 'Vehicle', 'pkg_vehicle');
  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).nth(1)).toContainText('BG2');
});

test('the menu and the dialog speak Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await showModule(page, 'Steering', 'pkg_steering');
  // The question, in Japanese, then cancelled.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: '公開する' }).click();
  const asked = page.getByRole('alertdialog');
  await expect(asked).toContainText('SSn1 を公開しますか？');
  await expect(asked).toContainText('Steering にはまだインターフェースがありません。');
  await asked.getByRole('button', { name: 'キャンセル' }).click();
  await expect(asked).toBeHidden();
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: '公開する' }).click();
  await expect(status(page)).toHaveText('SG1 を公開しました。Steering は公開要素だけを共有します。');
  await showModule(page, 'Vehicle', 'pkg_vehicle');
  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: '外部ゴールを追加…' }).click();
  await expect(dialog(page).getByTestId('away-published-hint')).toHaveText('このモジュールにはインターフェースがあるため、公開されている要素だけを表示しています。');
});

test.describe('the Public checkbox in Element Properties (UT8, R2)', () => {
  const box = (page: Page) => page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' });
  const popup = consequence;

  async function select(page: Page, id: string) {
    const area = (await canvas(page).boundingBox())!;
    const state = await hook(page);
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    const view = state.viewport!;
    await page.mouse.click(area.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, area.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
    await expect(page.getByTestId('element-identifier')).toHaveValue(id);
  }

  test('sets and clears the mark as the menu does; narrowing the module, and sharing it again, is said at the checkbox with Undo', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SG1');
    await expect(box(page)).not.toBeChecked();
    // What Public means is behind the (?), not under the checkbox.
    await page.getByTestId('element-public').getByRole('button', { name: 'About Public' }).click();
    await expect(await toggletipSaid(page.getByTestId('element-public-tip'))).toHaveText('Other modules can cite it.');
    await page.keyboard.press('Escape');
    await box(page).check();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
    const narrowed = 'SG1 made public: Steering now shares only its public elements.';
    await expect(popup(page)).toContainText(narrowed);
    await expect(status(page)).toHaveText(narrowed);
    await expect(page.getByTestId('status-undo')).toBeVisible();
    await expect(box(page)).toBeChecked();
    // Cleared: the last mark, and Steering shares everything again.
    await box(page).uncheck();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
    const shared = 'SG1 is no longer public: Steering shares all its elements again.';
    await expect(popup(page)).toContainText(shared);
    await expect(status(page)).toHaveText(shared);
    // The popup's Undo takes that back, and only that.
    await popup(page).getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
    await expect(popup(page)).toBeHidden();
    await expect(box(page)).toBeChecked();
    await expect.poll(() => revision(page)).toBe(4);
  });

  test('the first mark, which narrows what away elements cite, asks nothing: the popup names them, and Undo takes it back', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SSn1');
    await box(page).check();
    await expect(page.getByRole('alertdialog')).toHaveCount(0);
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
    const said = 'SSn1 made public: Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).';
    await expect(popup(page)).toContainText(said);
    await expect(status(page)).toHaveText(said);
    // From the status line, for whoever does not see the popup.
    await page.getByTestId('status-undo').click();
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
    await expect(box(page)).not.toBeChecked();
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
    await expect.poll(() => revision(page)).toBe(3);
  });

  test('a mark that changes only the element is said in the status line alone', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Braking', 'pkg_braking');
    // Braking has an interface already: making BG2 public only adds it.
    await select(page, 'BG2');
    await box(page).check();
    await expect.poll(() => drawnPublic(page, 'BG2')).toBe(true);
    await expect(status(page)).toHaveText('BG2 made public.');
    await expect(popup(page)).toBeHidden();
    // The status line offers Undo for it, as for any edit (UT3).
    await expect(page.getByTestId('status-undo')).toBeVisible();
    await box(page).uncheck();
    await expect.poll(() => drawnPublic(page, 'BG2')).toBe(false);
    await expect(popup(page)).toBeHidden();
  });

  test('is offered only where the menu offers it: not on a strategy, nor on an away element', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    const strategy = (await hook(page)).diagram!.diagram.nodes.find((node) => node.kind === 'strategy');
    if (strategy) {
      await select(page, strategy.id);
      await expect(page.getByTestId('element-public')).toHaveCount(0);
    }
    await showModule(page, 'Vehicle', 'pkg_vehicle');
    const away = (await hook(page)).diagram!.diagram.nodes.find((node) => node.away);
    expect(away).toBeDefined();
    const area = (await canvas(page).boundingBox())!;
    const view = (await hook(page)).viewport!;
    await page.mouse.click(area.x + (away!.bounds.x + away!.bounds.width / 2) * view.scale + view.offsetX, area.y + (away!.bounds.y + away!.bounds.height / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(away!.id);
    await expect(page.getByTestId('element-away-open')).toBeVisible();
    await expect(page.getByTestId('element-public')).toHaveCount(0);
  });

  test('speaks Japanese', async ({ page }) => {
    await opened(page, 'ja');
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SG1');
    const ja = page.getByTestId('element-public').getByRole('checkbox', { name: '公開' });
    await ja.check();
    await expect(popup(page)).toContainText('SG1 を公開しました。Steering は公開要素だけを共有します。');
    await page.getByTestId('element-public').getByRole('button', { name: '公開について' }).click();
    await expect(await toggletipSaid(page.getByTestId('element-public-tip'))).toHaveText('他のモジュールから引用できます。');
  });
});
