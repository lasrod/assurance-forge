// The undeveloped mark of a Goal or a Strategy, set and cleared from Element
// Properties and from its menu; and the repair, from the Problems panel, of an
// element the file joins by a support line where GSN has context.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const mark = (page: Page) => page.getByTestId('element-support');
/** The Support choice's option `name`: None, Undeveloped or By contract (UT7). */
const option = (page: Page, name: string) => mark(page).getByRole('radio', { name });

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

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

async function select(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function menuOf(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** Whether the diagram draws the undeveloped diamond on the node. */
async function marked(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.id === id)!.decorators.some((decorator) => decorator.type === 'undeveloped');
}

/** How the diagram joins `to` under `from`. */
async function line(page: Page, from: string, to: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.edges.find((edge) => edge.from === from && edge.to === to)?.kind ?? null;
}

test('a stale mark is cleared in Element Properties, and a supported goal then has no Support choice', async ({ page }) => {
  await opened(page);
  // The example marks `cl_sub_2` undeveloped though it has evidence.
  expect(await marked(page, 'cl_sub_2')).toBe(true);
  await select(page, 'cl_sub_2');
  await expect(option(page, 'Undeveloped')).toBeChecked();
  // The mark is out of date: a warning sign on the legend says so when it is clicked (UT2, EP3).
  const warning = mark(page).getByRole('button', { name: 'Warning about Support' });
  await warning.click();
  await expect(await toggletipSaid(page.getByTestId('element-support-tip'))).toHaveText('Warning: It has support, so the mark is out of date.');
  await page.keyboard.press('Escape');
  // By contract is not offered on a supported goal, and says why (UT4).
  await expect(option(page, 'By contract')).toHaveAttribute('aria-disabled', 'true');
  await expect(option(page, 'By contract')).toHaveAccessibleDescription('A supported Goal is not to be supported by contract.');
  // A click, not check(): the row goes with the mark, before check() could see it checked.
  await option(page, 'None').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await marked(page, 'cl_sub_2')).toBe(false);
  await expect(status(page)).toHaveText('Undeveloped mark of cl_sub_2 cleared.');
  // Supported, and no mark: nothing to choose, so no row (EP2).
  await expect(mark(page)).toHaveCount(0);
  await expect(page.getByTestId('element-properties')).not.toContainText('A supported element is not undeveloped.');

  // One undo step, and the row is back to clear it.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await marked(page, 'cl_sub_2')).toBe(true);
  await expect(option(page, 'Undeveloped')).toBeChecked();
});

test('a goal with no support is marked from its menu and from Element Properties; other elements have no mark', async ({ page }) => {
  await opened(page);
  // A supported Strategy, and what takes no support: no Support choice.
  for (const id of ['ar_1', 'ev_1', 'cl_assumption_1']) {
    await select(page, id);
    await expect(page.getByTestId('element-identifier')).toHaveValue(id);
    await expect(mark(page)).toHaveCount(0);
  }
  // A new Goal has no support.
  let menu = await menuOf(page, 'cl_top');
  // A supported Goal's menu does not offer the mark.
  await expect(menu.getByRole('menuitem', { name: /undeveloped/i })).toHaveCount(0);
  await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  const goal = (await hook(page)).selected!;
  expect(await marked(page, goal)).toBe(false);

  menu = await menuOf(page, goal);
  await menu.getByRole('menuitem', { name: 'Mark as undeveloped' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await marked(page, goal)).toBe(true);
  await expect(status(page)).toHaveText('G1 marked as undeveloped.');
  await expect(page.getByTestId('element-type')).toHaveText('Goal, undeveloped');

  await expect(option(page, 'Undeveloped')).toBeChecked();
  menu = await menuOf(page, goal);
  await expect(menu.getByRole('menuitem', { name: 'Clear the undeveloped mark' })).toBeVisible();
  await page.keyboard.press('Escape');
  await option(page, 'None').check();
  await expect.poll(async () => (await hook(page))?.revision).toBe(4);
  expect(await marked(page, goal)).toBe(false);
  await option(page, 'Undeveloped').check();
  await expect.poll(async () => (await hook(page))?.revision).toBe(5);
  expect(await marked(page, goal)).toBe(true);
  await expect(status(page)).toHaveText('G1 marked as undeveloped.');
});

// W113, #1636.
test('a strategy with no goal under it is marked from its menu and from Element Properties, and a goal added under it clears the mark', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'cl_top')).getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  const strategy = (await hook(page)).selected!;
  await (await menuOf(page, strategy)).getByRole('menuitem', { name: 'Mark as undeveloped' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await marked(page, strategy)).toBe(true);
  await expect(status(page)).toHaveText('S1 marked as undeveloped.');
  await expect(page.getByTestId('element-type')).toHaveText('Strategy, undeveloped');
  await expect(option(page, 'Undeveloped')).toBeChecked();
  // Only a goal's support comes by contract.
  await expect(mark(page).getByRole('radio')).toHaveCount(2);
  await mark(page).getByRole('button', { name: 'About Support' }).click();
  await expect(await toggletipSaid(page.getByTestId('element-support-tip'))).toHaveText('Undeveloped: support is still to come.');
  await page.keyboard.press('Escape');
  await option(page, 'None').check();
  await expect.poll(async () => (await hook(page))?.revision).toBe(4);
  expect(await marked(page, strategy)).toBe(false);
  await option(page, 'Undeveloped').check();
  await expect.poll(async () => (await hook(page))?.revision).toBe(5);
  await page.screenshot({ path: 'test-results/undeveloped-strategy.png' });
  await (await menuOf(page, strategy)).getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(6);
  // The diagram is laid out again: it follows the revision.
  await expect.poll(async () => marked(page, strategy)).toBe(false);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(7);
  await expect.poll(async () => marked(page, strategy)).toBe(true);
});

test('the problem of an assumption joined by a support line offers its repair, which is one undo step', async ({ page }) => {
  await opened(page);
  expect(await line(page, 'cl_sub_1', 'cl_assumption_1')).toBe('supportedBy');
  // The status bar's counts open the panel.
  await page.getByTestId('problem-counts').click();
  const problems = page.getByRole('listbox', { name: 'Problems' });
  const rows = problems.getByRole('option');
  const before = await rows.count();
  // Nothing is offered until a problem is chosen; each offers its own repair.
  await expect(page.getByTestId('problem-repair')).toHaveCount(0);
  await rows.filter({ hasText: 'AF-GSN-010' }).click();
  await expect(page.getByTestId('problem-repair').getByRole('button')).toHaveText('Clear the undeveloped mark of cl_sub_2');
  await rows.filter({ hasText: 'AF-GSN-004' }).click();
  const repair = page.getByTestId('problem-repair');
  await expect(repair.getByRole('button')).toHaveText('Join cl_assumption_1 as context');
  await repair.getByRole('button').click();

  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await line(page, 'cl_sub_1', 'cl_assumption_1')).toBe('inContextOf');
  await expect(status(page)).toHaveText('Assumption cl_assumption_1 joined as context.');
  await expect(rows).toHaveCount(before - 1);
  await expect(rows.filter({ hasText: 'AF-GSN-004' })).toHaveCount(0);
  await expect(page.getByTestId('problem-repair')).toHaveCount(0);
  expect((await hook(page)).selected).toBe('cl_assumption_1');

  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await line(page, 'cl_sub_1', 'cl_assumption_1')).toBe('supportedBy');
  await expect(rows.filter({ hasText: 'AF-GSN-004' })).toHaveCount(1);
});

test('a text left by a click on the mark is set, and then the mark is changed', async ({ page }) => {
  await opened(page);
  // None, clicked with a Goal's name still being typed.
  await select(page, 'cl_sub_2');
  await expect(option(page, 'Undeveloped')).toBeChecked();
  await page.getByTestId('element-name').fill('Renamed while marking');
  await option(page, 'None').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await marked(page, 'cl_sub_2')).toBe(false);
  await expect(page.getByTestId('element-name')).toHaveValue('Renamed while marking');
  await expect(status(page)).toHaveText(/^Undeveloped mark of .+ cleared.$/);
});

test('the mark and the repair are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, 'cl_sub_2');
  // A click, not check(), as in the first test: cl_sub_2 is supported, so the
  // row goes with the mark, and check() then waits for a radio that is gone
  // (#957, in WebKit on CI, whose answer can arrive before check() looks).
  await option(page, 'なし').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await marked(page, 'cl_sub_2')).toBe(false);
  await expect(status(page)).toHaveText('cl_sub_2 の未展開の印を外しました。');
  await expect(mark(page)).toHaveCount(0);
  await page.getByTestId('problem-counts').click();
  await page.getByRole('option').filter({ hasText: 'AF-GSN-004' }).click();
  await page.getByTestId('problem-repair').getByRole('button').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await line(page, 'cl_sub_1', 'cl_assumption_1')).toBe('inContextOf');
  await expect(status(page)).toContainText('を文脈としてつなぎました。');
});
