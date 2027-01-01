// Adding and removing elements from the canvas's context menu, and Edit ▸
// Undo and Redo (milestone 2). The menu lists the GSN kinds that can be
// added there, with no notes, and Move… and Remove for a node.

import { expect, test, type Page } from '@playwright/test';
import { consequence, subItem } from './patterns';
import { listenToStatus, statusHeard } from './status-said';
import { wait } from './waits';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';
// A node's menu offers the four core kinds first, and the rest under Add ▸ (#1450).
const KINDS = ['Add Goal', 'Add Strategy', 'Add Solution', 'Add Context'];

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
// Found by its class: its name follows the language.
const canvas = (page: Page) => page.locator('canvas.af-canvas');
/** What the diagram holds, in view or not (the hook's `drawn` counts only what is in view). */
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return { nodes: diagram!.diagram.nodes.length, edges: diagram!.diagram.edges.length };
};
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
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

/** Opens the add menu of a node by a right-click on it. */
async function menuOf(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

async function editMenu(page: Page, item: 'Undo' | 'Redo') {
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  return page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: item });
}

test('a right-click on a goal lists the four core kinds, Add and Challenge, Move and Remove (no uninstantiated mark in a case); choosing one adds it, selected, and Undo and Redo take it back and bring it again', async ({ page }) => {
  await opened(page);
  const menu = await menuOf(page, 'cl_top');
  await expect(menu).toHaveAccessibleName('Goal cl_top');
  await expect(menu.getByRole('menuitem')).toHaveText(
    [...KINDS.map((kind) => `${kind}$`), 'Add$', 'Challenge$', 'Move…', 'Connect to Parent…', 'Connect Child…', 'Remove'].map((kind) => new RegExp(`^${kind}`)),
  );
  for (const item of await menu.getByRole('menuitem').all()) await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  // No notes: an add item says only what it adds. Remove names its key.
  for (const kind of KINDS) await expect(menu.getByRole('menuitem', { name: kind })).toHaveAccessibleDescription('');
  await expect(menu.getByRole('menuitem', { name: 'Remove' })).toHaveAccessibleDescription('Delete');
  // The rarer kinds are under Add ▸, by their kind alone, with Use pattern…,
  // which takes a Goal with no support below it (TP10): this one has some.
  await subItem(menu, 'Add', 'Assumption');
  const more = page.getByRole('menu', { name: 'Add', exact: true });
  await expect(more.getByRole('menuitem')).toHaveText([/^Assumption$/, /^Justification$/, /^Use pattern…/]);
  await expect(more.getByRole('menuitem', { name: 'Use pattern…' })).toHaveAttribute('aria-disabled', 'true');
  await expect(more.getByRole('menuitem', { name: 'Assumption' })).toHaveAccessibleDescription('');
  // The challenges are under Challenge ▸; nothing challenges it, so it is not marked defeated (DF6).
  await subItem(menu, 'Challenge', 'Counter Goal');
  const challenge = page.getByRole('menu', { name: 'Challenge', exact: true });
  await expect(challenge.getByRole('menuitem')).toHaveText([/^Counter Goal$/, /^Counter Evidence$/, /^Mark Defeated/]);
  await expect(challenge.getByRole('menuitem', { name: 'Mark Defeated' })).toHaveAttribute('aria-disabled', 'true');
  // The right-clicked node is selected.
  expect((await hook(page)).selected).toBe('cl_top');
  const topBefore = await nodeCentre(page, 'cl_top');

  // A Goal under the top claim moves the top claim in the layout, over its
  // new children: the view follows, so it stays where it was on the screen.
  await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect(menu).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  const added = (await hook(page)).selected!;
  expect(added).not.toBe('cl_top');
  await expect(status(page)).toHaveText('Goal G1 added.');
  // Its identifier is given, and its name and description are the author's to write.
  await expect(page.getByTestId('element-type')).toHaveText('Goal');
  // The type is tied to its label, a group named Type (#1298).
  await expect(page.getByTestId('element-properties').getByRole('group', { name: 'Type', exact: true })).toContainText('Goal');
  await expect(page.getByTestId('element-identifier')).toHaveValue('G1');
  await expect(page.getByTestId('element-name')).toHaveValue('');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  const state = await hook(page);
  expect(state.revision).toBe(2);
  expect(state.diagram!.diagram.edges.some((edge) => edge.from === 'cl_top' && edge.to === added && edge.kind === 'supportedBy')).toBe(true);
  const topAfter = await nodeCentre(page, 'cl_top');
  expect(Math.abs(topAfter.x - topBefore.x)).toBeLessThan(1);
  expect(Math.abs(topAfter.y - topBefore.y)).toBeLessThan(1);

  await (await editMenu(page, 'Undo')).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
  await expect(status(page)).toHaveText('Undone: Goal G1 added.');
  expect((await hook(page)).selected).toBeNull();
  const redo = await editMenu(page, 'Redo');
  await expect(redo).not.toHaveAttribute('aria-disabled', 'true');
  await redo.click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(status(page)).toHaveText('Redone: Goal G1 added.');
  // Nothing more to redo.
  await expect(await editMenu(page, 'Redo')).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');
});

test('a leaf offers nothing to add, only its counters, an ACP, Move and Remove', async ({ page }) => {
  await opened(page);
  const menu = await menuOf(page, 'ev_1');
  // A Solution's Add ACP says why not yet (W33).
  await expect(menu.getByRole('menuitem')).toHaveText([
    // What the file holds, cited (W101, #1380), first, where Open evidence is.
    /^Cite existing evidence…/,
    /^Challenge$/,
    /^Add ACP$/,
    /^Select Line/,
    /^Move…/,
    /^Connect to another parent…/,
    /^Remove/,
  ]);
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  expect((await hook(page))?.revision).toBe(1);
});

test('a Strategy is added alone, takes only Goals under it, and develops an undeveloped goal', async ({ page }) => {
  await opened(page);
  const undeveloped = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'cl_sub_2')!;
  expect(undeveloped.decorators.some((decorator) => decorator.type === 'undeveloped')).toBe(true);
  let menu = await menuOf(page, 'cl_sub_2');
  await menu.getByRole('menuitem', { name: 'Add Strategy' }).click();
  // The Strategy and its line, and nothing under it.
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(status(page)).toHaveText('Strategy S1 added.');
  const state = await hook(page);
  const developed = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_sub_2')!;
  expect(developed.decorators.some((decorator) => decorator.type === 'undeveloped')).toBe(false);
  const strategy = state.selected!;
  expect(state.diagram!.diagram.nodes.find((node) => node.id === strategy)!.kind).toBe('strategy');
  expect(state.diagram!.diagram.edges.filter((edge) => edge.from === strategy)).toHaveLength(0);

  // Under the Strategy: a Goal and its context, never a Strategy or a Solution.
  menu = await menuOf(page, strategy);
  await expect(menu.getByRole('menuitem')).toHaveText([
    /^Add Goal/,
    /^Add Context/,
    /^Add$/,
    /^Challenge$/,
    /^Mark as undeveloped$/,
    /^Select Line/,
    /^Move…/,
    /^Connect Child…/,
    /^Remove/,
  ]);
  await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 10, edges: 9 });
  await expect(status(page)).toHaveText('Goal G1 added.');
  const goal = (await hook(page)).selected!;
  expect((await hook(page)).diagram!.diagram.edges.some((edge) => edge.from === strategy && edge.to === goal)).toBe(true);

  // Each is one undo step; the first takes the Strategy and the development back.
  await page.keyboard.press('Control+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await page.keyboard.press('Control+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
  const again = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'cl_sub_2')!;
  expect(again.decorators.some((decorator) => decorator.type === 'undeveloped')).toBe(true);
  await page.keyboard.press('Control+y');
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
});

test('Delete removes a node with nothing under it at once, and selects what it was under', async ({ page }) => {
  await opened(page);
  const point = await nodeCentre(page, 'ev_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_1');
  await page.keyboard.press('Delete');
  await expect.poll(() => counts(page)).toEqual({ nodes: 7, edges: 6 });
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(status(page)).toHaveText('Solution ev_1 removed.');
  expect((await hook(page)).selected).toBe('cl_sub_1');
  await page.keyboard.press('Control+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
});

// An agent's news after an edit from the canvas is the status line's; the
// popup at the node keeps saying the edit its Undo takes back (#1075).
test('an agent’s news leaves the popup at the node saying the edit', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&agents=fake');
  await (await menuOf(page, 'cl_sub_1')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 5, edges: 4 });
  const said = 'Goal cl_sub_1 and 2 elements under it removed.';
  await expect(consequence(page)).toContainText(said);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'cl_top' }));
  await expect(status(page)).toHaveText(`Claude Code filed F1 on Goal cl_top · ${said}`);
  await expect(consequence(page)).toContainText(said);
  await expect(consequence(page)).not.toContainText('Claude Code');
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
});

test('removing a node with elements under it removes them at once, says so where it was, and Undo brings them back (R4)', async ({ page }) => {
  await opened(page);
  // A Context under the top claim, for Ctrl+Z to have something to take back.
  await (await menuOf(page, 'cl_top')).getByRole('menuitem', { name: 'Add Context' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await (await menuOf(page, 'cl_sub_1')).getByRole('menuitem', { name: 'Remove' }).click();
  // No question: the edit is made, one undo step.
  await expect.poll(() => counts(page)).toEqual({ nodes: 6, edges: 5 });
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  const said = 'Goal cl_sub_1 and 2 elements under it removed.';
  await expect(status(page)).toHaveText(said);
  await expect(page.getByTestId('status-undo')).toBeVisible();
  // More went than the node: the popup where it was says so too (UT3).
  await expect(consequence(page)).toContainText(said);
  // What it was under is selected.
  expect((await hook(page)).selected).toBe('ar_1');
  // The popup's Undo brings all three back, and only them.
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(consequence(page)).toBeHidden();
  await expect(page.getByTestId('status-undo')).toHaveCount(0);

  // From the keyboard: Delete, then the status line's Undo.
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await page.keyboard.press('Delete');
  await expect.poll(() => counts(page)).toEqual({ nodes: 6, edges: 5 });
  await expect(consequence(page)).toContainText(said);
  await page.getByTestId('status-undo').click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  // The Context added first stays: each Undo took back only its removal.
  await page.keyboard.press('Control+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
});

test('removing a node says it in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await (await menuOf(page, 'cl_sub_1')).getByRole('menuitem', { name: '削除', exact: true }).click();
  const said = 'ゴール cl_sub_1 とその下の 2 個の要素を削除しました。';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  await expect(consequence(page).getByRole('button', { name: '元に戻す' })).toBeVisible();
});

test('Shift+F10 opens the selected node’s menu from the keyboard, and Enter adds the first kind', async ({ page }) => {
  await opened(page);
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await page.keyboard.press('Shift+F10');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Add Goal' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(status(page)).toHaveText('Goal G1 added.');
  // Escape returned focus to the canvas: its keys work again.
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

test('the context-menu key opens the selected node’s menu, and the browser’s own menu stays off it', async ({ page }) => {
  await opened(page);
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await page.keyboard.press('ContextMenu');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  const first = menu.getByRole('menuitem', { name: 'Add Goal' });
  await expect(first).toBeFocused();
  // On Windows the key's contextmenu event arrives after the menu has taken
  // focus. DATUM's menu cancels it, so the browser shows no menu of its own
  // over it; this keeps that so.
  const cancelled = await first.evaluate((item) => {
    const event = new MouseEvent('contextmenu', { bubbles: true, cancelable: true });
    item.dispatchEvent(event);
    return event.defaultPrevented;
  });
  expect(cancelled).toBe(true);
  await expect(menu).toBeVisible();
  await page.keyboard.press('Escape');
});

test('Shift+F10 with a line selected opens the line’s menu, as a right-click on it does', async ({ page }) => {
  await opened(page);
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.from === 'cl_sub_1' && candidate.to === 'ev_1')!;
  const [a, b] = [edge.points[0], edge.points[1]];
  const view = state.viewport!;
  await page.mouse.click(box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX, box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY);
  // The line is selected: a selection that is no node's id.
  await expect
    .poll(async () => {
      const { selected, diagram } = await hook(page);
      return selected !== null && !diagram!.diagram.nodes.some((node) => node.id === selected);
    })
    .toBe(true);
  await page.keyboard.press('Shift+F10');
  await expect(page.getByRole('menu', { name: 'Line' })).toBeVisible();
});

test('Ctrl+Z held down undoes every add and ends on Undone, not on a refusal', async ({ page }) => {
  await opened(page);
  for (let added = 1; added <= 3; added += 1) {
    const menu = await menuOf(page, 'cl_top');
    await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
    await expect.poll(async () => (await hook(page))?.revision).toBe(1 + added);
  }
  await page.locator('.af-canvas-host').focus();
  // Repeats of a key held down: more than there are adds to undo.
  await page.keyboard.down('Control');
  for (let repeat = 0; repeat < 8; repeat += 1) await page.keyboard.down('z');
  await page.keyboard.up('z');
  await page.keyboard.up('Control');
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
  await expect(await editMenu(page, 'Undo')).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');
  await expect(status(page)).toHaveText('Undone: Goal G1 added.');
});

test('the empty canvas leads to a pattern or a module, not a second top goal, and a line’s menu is its own', async ({ page }) => {
  await opened(page);
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 12, box.y + box.height - 12, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toHaveAccessibleName('Add');
  // The module has its top goal: a Goal added here would be a second (#1453, MB2).
  await expect(menu.getByRole('menuitem')).toHaveText([/^Use pattern…/, /^New Module…/]);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);

  // The line from cl_sub_1 down to ev_1, at its middle, in view as the Goal
  // added beside the tree is brought in: its menu is the line's (R4), not
  // the empty canvas's. (Once a line had none; this passed only while the
  // Goal centred in view left the line off the canvas, #765.)
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.from === 'cl_sub_1' && candidate.to === 'ev_1')!;
  const [a, b] = [edge.points[0], edge.points[1]];
  const view = state.viewport!;
  await page.mouse.click(
    box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX,
    box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await expect(page.getByRole('menu')).toHaveAccessibleName('Line');
});

test('an edit keeps the Argument Navigator’s closed branches closed', async ({ page }) => {
  await opened(page);
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  const branch = navigator.getByRole('treeitem', { name: /Reasoning_ArchitectureAndVerification/ });
  await branch.focus();
  await page.keyboard.press('ArrowLeft');
  await expect(navigator.getByRole('treeitem')).toHaveCount(3);
  const menu = await menuOf(page, 'ctx_1');
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  // A Context under the top claim adds a row; the closed branch stays closed.
  await (await menuOf(page, 'cl_top')).getByRole('menuitem', { name: 'Add Context' }).click();
  await expect(navigator.getByRole('treeitem')).toHaveCount(4);
  await expect(branch).toHaveAttribute('aria-expanded', 'false');
});

test('a new element’s ID is in the Argument Navigator’s ID column, not where its description goes', async ({ page }) => {
  await opened(page);
  await (await subItem((await menuOf(page, 'cl_top')), 'Add', 'Assumption')).click();
  await expect(status(page)).toHaveText('Assumption A1 added.');
  // Its name starts with its kind, as it has no text (#1294).
  const row = page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /^Assumption A1( ?,|$)/ });
  await expect(row.locator('.datum-list-item-label')).toHaveText('');
  await expect(row.locator('.af-tree-meta')).toContainText('A1');
});

test('the menu and the edits are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const menu = await menuOf(page, 'ev_1');
  await expect(menu.getByRole('menuitem')).toHaveText([/^既存の証拠を引用…/, /^異議$/, /^ACP を追加$/, /^線を選択/, /^移動…/, /^別の親にもつなぐ…/, /^削除/]);
  await page.keyboard.press('Escape');
  await (await subItem((await menuOf(page, 'cl_top')), '追加', '仮定')).click();
  await expect(status(page)).toHaveText('仮定 A1 を追加しました。');
  await page.keyboard.press('Control+z');
  await expect(status(page)).toHaveText('元に戻しました：仮定 A1 を追加しました。');
});

test('Element Properties changes an element’s ID, name and description; each is one undo step, and a refused ID changes nothing', async ({ page }) => {
  await opened(page);
  const point = await nodeCentre(page, 'cl_top');
  await page.mouse.click(point.x, point.y);
  const id = page.getByTestId('element-identifier');
  const name = page.getByTestId('element-name');
  const statement = page.getByTestId('element-statement');
  await expect(id).toHaveValue('cl_top');
  const nameBefore = await name.inputValue();
  const text = async () => (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'cl_top')!.text.map((line) => line.text).join(' ');

  // Enter applies a single line: the diagram and the tree show it.
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(status(page)).toHaveText('Name changed.');
  expect((await hook(page))?.revision).toBe(2);
  expect(await text()).toContain('Braking is safe');
  await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /Braking is safe/ })).toBeVisible();

  // Enter in the description is a new line; leaving the field applies it.
  await statement.fill('The braking function');
  await statement.press('Enter');
  await statement.pressSequentially('is acceptably safe.');
  await id.focus();
  await expect(status(page)).toHaveText('Description changed.');
  await expect(statement).toHaveValue('The braking function\nis acceptably safe.');
  expect((await hook(page))?.revision).toBe(3);

  await id.fill('G1');
  await id.press('Enter');
  await expect(status(page)).toHaveText('ID changed.');
  expect(await text()).toContain('G1');
  // The element is the same one: the selection is by its SACM id, which stays.
  expect((await hook(page)).selected).toBe('cl_top');

  // An empty ID, and another element's, are refused (#1300): the field
  // keeps what was typed, marked invalid, with the reason beside it as its
  // description, said once, by the field: the status line shows it, quiet.
  await listenToStatus(page);
  await id.fill('');
  await id.press('Enter');
  await expect(status(page)).toHaveText('Nothing changed. An ID cannot be empty.');
  await expect(id).toHaveValue('');
  await expect(id).toHaveAttribute('aria-invalid', 'true');
  await expect(id).toHaveAccessibleDescription(/Error: An ID cannot be empty\./);
  // Escape puts the ID back, and the error goes.
  await id.press('Escape');
  await expect(id).toHaveValue('G1');
  await expect(id).not.toHaveAttribute('aria-invalid');
  await expect(id).not.toHaveAccessibleDescription(/Error/);
  await id.fill('cl_sub_2');
  await id.press('Enter');
  await expect(status(page)).toHaveText('Nothing changed. Another element of this module has that ID.');
  await expect(id).toHaveValue('cl_sub_2');
  await expect(id).toHaveAttribute('aria-invalid', 'true');
  await expect(id).toHaveAccessibleDescription(/Error: Another element of this module has that ID\./);
  await expect(page.getByTestId('element-properties').locator('.datum-field-message[data-tone="error"]')).toHaveText('Error: Another element of this module has that ID.');
  await expect(page.getByTestId('element-properties').locator('.datum-field-message[data-tone="error"]')).toBeVisible();
  await expect(id).toBeFocused();
  expect(await statusHeard(page)).toEqual(['Error: An ID cannot be empty.', 'Error: Another element of this module has that ID.']);
  // Left, it is not sent again; Escape puts the ID back.
  await statement.focus();
  await id.focus();
  await expect(id).toHaveValue('cl_sub_2');
  await id.press('Escape');
  await expect(id).toHaveValue('G1');
  await expect(id).not.toHaveAttribute('aria-invalid');
  // A character a file cannot hold is refused for what it is, and kept to be
  // corrected. U+FFFF: Firefox drops a control character from a field, so
  // U+0001 would reach the core in two browsers only.
  const unheld = `Braking${String.fromCharCode(0xffff)} is safe`;
  await name.fill(unheld);
  await name.press('Enter');
  await expect(status(page)).toHaveText(
    'Nothing changed. The text holds a character a file cannot hold, such as a control character. Remove it and try again.',
  );
  await expect(name).toHaveValue(unheld);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await name.press('Escape');
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
  // Escape puts back what was there and keeps the focus in the field (#861),
  // and the same text again is no change.
  await name.fill('Not kept');
  await name.press('Escape');
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).toBeFocused();
  // Escape is an edit of the field's own, so the browser's undo takes back
  // what is typed after it, then the Escape, and never mixes the texts:
  // Chromium and WebKit once made it 'Braking is safeBraking is safe'.
  await page.keyboard.press('End');
  await page.keyboard.type('x');
  await expect(name).toHaveValue('Braking is safex');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(name).toHaveValue('Braking is safe');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(name).toHaveValue('Not kept');
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect(name).toHaveValue('Braking is safe');
  await name.press('Enter');
  // A second Escape has nothing to put back, and the focus stays. That the
  // key goes on to the panel is checked in TextProperty.test.tsx.
  await name.press('Escape');
  await expect(name).toBeFocused();
  expect((await hook(page))?.revision).toBe(4);

  // Each change is one undo step.
  await (await editMenu(page, 'Undo')).click();
  await expect(id).toHaveValue('cl_top');
  await (await editMenu(page, 'Undo')).click();
  await (await editMenu(page, 'Undo')).click();
  await expect(name).toHaveValue(nameBefore);
  await expect.poll(async () => (await hook(page))?.revision).toBe(7);
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' })).toHaveAttribute('aria-disabled', 'true');
});

// A refusal that comes once its field is gone, or out of sight, has no field
// to say it: the status line says it, heard (#1300).
for (const away of ['the Element section closed', 'Element Properties turned off'] as const) {
  test(`a refused ID sent as ${away} is said by the status line`, async ({ page }) => {
    // The answer comes after the field has gone.
    await opened(page, '&slowTexts=1500');
    const point = await nodeCentre(page, 'cl_top');
    await page.mouse.click(point.x, point.y);
    const id = page.getByTestId('element-identifier');
    await expect(id).toHaveValue('cl_top');
    await listenToStatus(page);
    await id.fill('cl_sub_2');
    if (away === 'the Element section closed') {
      const section = page.getByTestId('element-properties').getByRole('button', { name: 'Element', exact: true });
      await section.click();
      await expect(section).toHaveAttribute('aria-expanded', 'false');
    } else {
      await page.getByRole('menuitem', { name: 'View', exact: true }).click();
      await page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox', { name: 'Element Properties', exact: true }).click();
      await page.keyboard.press('Escape');
      await expect(id).toHaveCount(0);
    }
    const refused = 'Nothing changed. Another element of this module has that ID.';
    await expect(status(page)).toHaveText(refused, { timeout: wait(10_000) });
    await expect(status(page)).not.toHaveAttribute('aria-hidden', 'true');
    await expect.poll(() => statusHeard(page)).toContain(refused);
  });
}

test('a field left without typing changes nothing, even when the text has space around it; typing after Enter is kept', async ({ page }) => {
  await page.goto('/');
  // A goal whose name the file holds with a space after it.
  await page.getByTestId('open-file').setInputFiles({
    name: 'spaced.sacm.xmi',
    mimeType: 'application/xml',
    buffer: Buffer.from(`<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="Safe "/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>`),
  });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const point = await nodeCentre(page, 'g1');
  await page.mouse.click(point.x, point.y);
  const id = page.getByTestId('element-identifier');
  const name = page.getByTestId('element-name');
  await expect(name).toHaveValue('Safe ');

  // Through the fields and out, typing nothing: no change, no undo step.
  await id.focus();
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await name.focus();
  await name.press('Enter');
  expect((await hook(page))?.revision).toBe(1);
  await expect(name).toHaveValue('Safe ');

  // Enter applies, and what is typed straight after it stays in the field.
  await name.fill('Braking');
  await name.press('Enter');
  await name.pressSequentially(' is safe');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(name).toHaveValue('Braking is safe');
  await name.press('Enter');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await expect(name).toHaveValue('Braking is safe');
});
