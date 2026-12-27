// A contract module made, given its away elements and removed (W71 to W74
// of the mapping record; K2 of the modular contracts plan): New Contract
// Module… in the Case Explorer, a name and two or more modules, a module
// without an interface unavailable saying why; its top away goal added on
// its canvas, an away goal and an away context under that, each citing what
// a participant's interface publishes; and, once empty, removed.

import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';

const SAMPLE = 'contract.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
// Its name is translated: found by where it is.
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const revision = async (page: Page) => (await hook(page))?.revision;
const rows = (page: Page) => dialog(page).getByTestId('away-elements').getByRole('grid').locator('tbody [role="row"]');

async function opened(page: Page, query = '&lang=en', sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Opens the menu of the node `id`, or of the empty canvas, by a right-click. */
async function menuOf(page: Page, id: string | null) {
  const box = (await canvas(page).boundingBox())!;
  if (id === null) {
    await page.mouse.click(box.x + 40, box.y + 40, { button: 'right' });
  } else {
    const state = await hook(page);
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    const view = state.viewport!;
    await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
      button: 'right',
    });
  }
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The away elements drawn: identifier, kind and the module each names. */
async function aways(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes
    .filter((node) => node.away)
    .map((node) => [node.text.find((line) => line.role === 'identifier')?.text ?? null, node.kind, node.away!.label.map((line) => line.text).join(' ')])
    .sort((a, b) => String(a[0]).localeCompare(String(b[0])));
}

/** The id of the node drawn with the identifier `identifier`. */
async function nodeId(page: Page, identifier: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.text.some((line) => line.role === 'identifier' && line.text === identifier))!.id;
}

test('a contract module is made between two modules, given away elements, emptied and removed', async ({ page }) => {
  await opened(page);
  // New Contract Module… from the file's row.
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('New contract module');
  const name = dialog(page).getByTestId('contract-module-name');
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('New contract');
  const vehicle = dialog(page).getByTestId('contract-module-participant-pkg_vehicle');
  const braking = dialog(page).getByTestId('contract-module-participant-pkg_braking');
  await expect(dialog(page).getByTestId('contract-module-participants').getByRole('checkbox')).toHaveCount(2);
  // Create is unavailable until two modules are chosen, and says what to do,
  // on the button and beside the list (#1308).
  const why = 'Choose at least two modules for the contract to relate';
  const create = dialog(page).getByTestId('contract-module-confirm');
  const missing = dialog(page).getByTestId('contract-module-missing');
  await expect(create).toHaveAttribute('aria-disabled', 'true');
  await expect(missing).toHaveText(why);
  // Unavailable, not disabled: a click is taken, and says why.
  await create.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: why })).toBeVisible();
  await expect(create).toHaveAccessibleDescription(why);
  await expect.poll(() => revision(page)).toBe(1);
  await name.fill('Braking supply');
  // The list is described by it.
  await expect(dialog(page).getByRole('group', { name: 'Modules', exact: true })).toHaveAccessibleDescription(why);
  await vehicle.check();
  await expect(missing).toHaveText(why);
  // Two chosen: its words go, its line stays, so nothing moves.
  const before = (await create.boundingBox())!.y;
  await braking.check();
  await expect(missing).toHaveText(/^\s*$/);
  expect((await create.boundingBox())!.y).toBe(before);
  await expect(create).not.toHaveAttribute('aria-disabled', 'true');
  // One unchosen: said again, in the same place.
  await braking.uncheck();
  await expect(missing).toHaveText(why);
  await braking.check();
  await create.click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Contract module Braking supply made between Vehicle, Braking.');
  // The row it was chosen from has the focus again (#1242).
  await expect(row(page, /^ContractModule/)).toBeFocused();
  await expect.poll(() => revision(page)).toBe(2);
  // It is shown, empty, and its row says what it is.
  const contract = row(page, /^Braking supply/);
  await expect(contract).toContainText('Contract module');
  const made = await shown(page);
  expect(made).not.toBeNull();
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(0);
  await page.screenshot({ path: test.info().outputPath('contract-module-made.png') });
  // No Goal is built there: Element, with nothing selected, offers its top away goal alone, as its canvas does (#1453).
  await page.getByRole('menuitem', { name: 'Element', exact: true }).click();
  const element = page.getByRole('menu', { name: 'Element' });
  await expect(element.getByRole('menuitem')).toHaveText(['Add Away Goal…']);
  await page.keyboard.press('Escape');

  // Its canvas adds its top away goal, from a participant's interface.
  let menu = await menuOf(page, null);
  await expect(menu.getByRole('menuitem')).toHaveText(['Add Away Goal…']);
  await menu.getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away goal under Braking supply');
  await expect(rows(page).first()).toBeVisible();
  // The top away goal supports nothing and is no context: by support, fixed.
  const join = dialog(page).getByRole('radiogroup', { name: 'Joined' });
  await expect(join.getByRole('radio', { name: 'In support' })).toBeChecked();
  await expect(join.getByRole('radio', { name: 'As context' })).toBeDisabled();
  const goal = rows(page).filter({ hasText: 'G2' });
  await goal.click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Goal G2 of module VehicleInterface added.');
  await expect.poll(() => revision(page)).toBe(3);

  // Under it, an away goal of the other module, by support, and an away
  // context; no away solution, and no away justification, which neither
  // interface publishes.
  const top = await nodeId(page, 'G2');
  menu = await menuOf(page, top);
  await expect(menu.getByRole('menuitem', { name: /^Add (Goal|Strategy|Solution)/ })).toHaveCount(0);
  // Under Add ▸ (#1450).
  const awayGoal = await subItem(menu, 'Add', 'Away Goal…');
  await expect(page.getByRole('menu', { name: 'Add', exact: true }).getByRole('menuitem', { name: /^Away/ })).toHaveText(['Away Goal…', 'Away Context…', 'Away Assumption…']);
  await awayGoal.click();
  await dialog(page).getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ }).click();
  await page.getByRole('listbox').getByRole('option', { name: /^Braking/ }).click();
  await rows(page).filter({ hasText: 'BG1' }).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(4);
  menu = await menuOf(page, top);
  await (await subItem(menu, 'Add', 'Away Context…')).click();
  await dialog(page).getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ }).click();
  await page.getByRole('listbox').getByRole('option', { name: /^Braking/ }).click();
  await rows(page).filter({ hasText: 'BC1' }).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(5);
  expect(await aways(page)).toEqual([
    ['BC1', 'context', 'BrakingInterface'],
    ['BG1', 'goal', 'BrakingInterface'],
    ['G2', 'goal', 'VehicleInterface'],
  ]);
  const edges = (await hook(page)).diagram!.diagram.edges.map((edge) => edge.kind).sort();
  expect(edges).toEqual(['inContextOf', 'supportedBy']);
  await page.screenshot({ path: test.info().outputPath('contract-module-away.png') });

  // While it holds them, it cannot be removed, and says why.
  await contract.click({ button: 'right' });
  const explorerMenu = page.getByRole('menu', { name: 'Case Explorer: Braking supply' });
  await expect(explorerMenu.getByRole('menuitem', { name: 'Rename Contract Module…' })).toBeVisible();
  await expect(explorerMenu.getByRole('menuitem', { name: /^Remove Contract Module/ })).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');

  // Emptied, element by element.
  for (const identifier of ['BC1', 'BG1', 'G2']) {
    const before = (await revision(page))!;
    menu = await menuOf(page, await nodeId(page, identifier));
    await menu.getByRole('menuitem', { name: 'Remove' }).click();
    await expect.poll(() => revision(page)).toBe(before + 1);
  }
  expect((await hook(page)).diagram!.diagram.nodes).toHaveLength(0);

  // Then removed: the whole case is shown again.
  await contract.click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Braking supply' }).getByRole('menuitem', { name: 'Remove Contract Module' }).click();
  await expect(status(page)).toHaveText('Contract module Braking supply removed.');
  await expect(row(page, /^Braking supply/)).toHaveCount(0);
  // One undo brings it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Braking supply/)).toHaveCount(1);
});

test('a module without an interface is unavailable in the dialog and says why', async ({ page }) => {
  await opened(page);
  // A module with no interface, made first.
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Module…' }).click();
  await page.keyboard.type('Steering');
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module Steering added.');
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  const participants = dialog(page).getByTestId('contract-module-participants').getByRole('checkbox');
  await expect(participants).toHaveCount(3);
  const steering = participants.nth(2);
  await expect(steering).toHaveAttribute('aria-disabled', 'true');
  await steering.click({ force: true });
  await expect(steering).not.toBeChecked();
  const why = 'This module has no interface: make one of its elements public first.';
  await expect(page.locator('.datum-tooltip').filter({ hasText: why })).toBeVisible();
  await expect(steering).toHaveAccessibleDescription(why);
  await page.screenshot({ path: test.info().outputPath('contract-module-unavailable.png') });
});

test('a contract module is made in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: '新しい契約モジュール…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('新しい契約モジュール');
  await dialog(page).getByTestId('contract-module-participant-pkg_vehicle').check();
  await dialog(page).getByTestId('contract-module-participant-pkg_braking').check();
  await dialog(page).getByTestId('contract-module-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Vehicle、Braking');
});

test('the dialog says what a contract module is behind the (?) by its title (#1308)', async ({ page }) => {
  await opened(page);
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  const tip = dialog(page).getByTestId('contract-module-tip').getByRole('button', { name: 'About contract modules' });
  await tip.click();
  await expect(page.getByText('A contract module records how a goal of one module is supported by goals of others, through their interfaces (GSN §2:9.4).')).toBeVisible();
});

test('in a case of fewer than two modules, New Contract Module… is unavailable and says why (#1308)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await explorer(page).getByRole('treeitem').first().click({ button: 'right' });
  const item = page.getByRole('menuitem', { name: 'New Contract Module…' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('A contract needs two modules to relate');
  // Chosen, it says why beside the menu, and no dialog opens.
  await item.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'A contract needs two modules to relate' })).toBeVisible();
  await expect(page.getByRole('dialog', { name: 'New contract module' })).toHaveCount(0);
});

test('a line removed in a contract module is drawn again with Connect to Parent… (#1629)', async ({ page }) => {
  await opened(page);
  await row(page, /^BrakingContract/).click();
  await expect.poll(() => shown(page)).toBe('contract_braking');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const joined = async () =>
    (await hook(page)).diagram!.diagram.edges.map((edge) => `${edge.from} ${edge.kind} ${edge.to}`).sort();
  const before = await joined();
  expect(before).toContain('away_required supportedBy away_provided');
  for (const [child, line] of [
    ['away_provided', 'away_required supportedBy away_provided'],
    ['away_context', 'away_provided inContextOf away_context'],
  ] as const) {
    const at = (await revision(page))!;
    const state = await hook(page);
    const edge = state.diagram!.diagram.edges.find((candidate) => candidate.to === child)!;
    const [a, b] = edge.points.slice(-2);
    const box = (await canvas(page).boundingBox())!;
    const view = state.viewport!;
    await page.mouse.click(box.x + ((a!.x + b!.x) / 2) * view.scale + view.offsetX, box.y + ((a!.y + b!.y) / 2) * view.scale + view.offsetY, { button: 'right' });
    await page.getByRole('menu').getByRole('menuitem', { name: 'Remove Line' }).click();
    await expect.poll(() => revision(page)).toBe(at + 1);
    expect(await joined()).toEqual(before.filter((other) => other !== line));

    // It stands alone: its first parent, and only the away goals are offered.
    await (await menuOf(page, child)).getByRole('menuitem', { name: 'Connect to Parent…' }).click();
    await page.locator('.af-move-banner').getByRole('button', { name: 'Choose from list…' }).click();
    const offered = dialog(page).getByRole('grid').locator('tbody [role="row"]');
    await expect(offered).toHaveCount(child === 'away_provided' ? 1 : 2);
    await page.screenshot({ path: test.info().outputPath(`contract-connect-${child}.png`) });
    await page.keyboard.press('Escape');
    await expect(dialog(page)).toBeHidden();
    // By a click in the diagram.
    if (!(await page.locator('.af-move-banner').isVisible())) await (await menuOf(page, child)).getByRole('menuitem', { name: 'Connect to Parent…' }).click();
    const parent = line.split(' ')[0]!;
    const now = await hook(page);
    const bounds = now.diagram!.diagram.nodes.find((node) => node.id === parent)!.bounds;
    const shownAt = now.viewport!;
    await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * shownAt.scale + shownAt.offsetX, box.y + (bounds.y + bounds.height / 2) * shownAt.scale + shownAt.offsetY);
    await expect.poll(() => revision(page)).toBe(at + 2);
    expect(await joined()).toEqual(before);
  }
  await page.screenshot({ path: test.info().outputPath('contract-connect-again.png') });
});

test('a goal two participants publish is cited through the one it was chosen in (#1771)', async ({ page }) => {
  // BG1 is published by Braking's interface and, promoted, by System's.
  await opened(page, '&lang=en', 'nested-modules.sacm.xmi');
  await row(page, /^NestedModules/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  await dialog(page).getByTestId('contract-module-participant-pkg_system').check();
  await dialog(page).getByTestId('contract-module-participant-pkg_braking').check();
  await dialog(page).getByTestId('contract-module-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);

  await (await menuOf(page, null)).getByRole('menuitem', { name: 'Add Away Goal…' }).click();
  await dialog(page).getByTestId('away-module').getByRole('button', { name: /Module$/ }).click();
  await page.getByRole('listbox').getByRole('option', { name: /^All modules/ }).click();
  // A row for each, one alone chosen.
  const twice = rows(page).filter({ hasText: 'BG1' });
  await expect(twice).toHaveCount(2);
  await expect(rows(page).and(page.locator('[aria-selected="true"]'))).toHaveCount(1);
  await twice.filter({ has: page.getByRole('gridcell', { name: 'Braking', exact: true }) }).click();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(3);
  expect(await aways(page)).toEqual([['BG1', 'goal', 'BrakingInterface']]);
});
