// The case's checks of a pattern's use (pattern templates plan, T5; R36,
// W82 and AF-GSN-033 of the mapping record): Element Properties of an
// instance names its pattern, version and element, and shows the element in
// the pattern's diagram; a token left in an instance is a problem; and the
// copy is removed from the Case Explorer only while no instance names it.

import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wait } from './waits';

const PATTERN = fileURLToPath(new URL('../../testdata/sacm/pattern-use.sacm.xmi', import.meta.url));

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.getByRole('region', { name: 'Case Explorer' });
const copyRow = (page: Page) => explorer(page).getByRole('treeitem', { name: /^Argument over each command/ });
const problems = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? { nodes: diagram.diagram.nodes.length, edges: diagram.diagram.edges.length } : null;
};
/** The SACM id of the node drawn with `identifier`. */
const drawn = async (page: Page, identifier: string) =>
  (await hook(page)).diagram!.diagram.nodes.find((node) => node.text.some((line) => line.role === 'identifier' && line.text === identifier))!.id;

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

/**
 * A new case with the fixture used on its G1: `commands` the instances of
 * G2's solid ball, the assumption A1 included or not.
 */
async function used(page: Page, commands: string, assumption: boolean, nodes: number) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/');
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  const goal = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  const point = await nodeCentre(page, goal);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const chooser = page.waitForEvent('filechooser');
  await (await subItem(page.getByRole('menu').first(), 'Add', 'Use pattern…')).click();
  await (await chooser).setFiles(PATTERN);
  await expect(dialog(page)).toBeVisible();
  await dialog(page).getByLabel('{list}', { exact: true }).fill('the shell’s command table');
  await dialog(page).getByRole('radio', { name: assumption ? 'Include' : 'Leave out' }).check();
  await dialog(page).getByTestId('use-pattern-list-G2').fill(commands);
  await expect(page.getByTestId('use-pattern-picture')).toHaveAttribute('data-nodes', String(nodes));
  await page.getByTestId('use-pattern-apply').click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(async () => (await counts(page))?.nodes).toBe(nodes);
  // All of it in view, so each node can be clicked.
  await page.getByRole('button', { name: 'Fit to view' }).click();
}

async function copyMenu(page: Page) {
  await copyRow(page).click({ button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu.getByRole('menuitem', { name: 'Remove Pattern' });
}

test('Element Properties of an instance names its pattern, version and element, and shows the element in the pattern', async ({ page }) => {
  await used(page, 'open_case', true, 9);
  // G2 is the instance of the pattern's G2; G1 stands for its concrete top.
  await select(page, await drawn(page, 'G1'));
  await expect(page.getByTestId('element-instance')).toHaveCount(0);
  await select(page, await drawn(page, 'G2'));
  await expect(page.getByTestId('element-instance')).toContainText('Pattern');
  await expect(page.getByTestId('element-instance')).toContainText('Argument over each command (version 1.1)');
  const open = page.getByTestId('element-instance-open');
  await expect(open).toHaveText('Show G2 in the pattern');
  await open.click();
  // The pattern's diagram, read only, its G2 selected.
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleName('GSN diagram of a pattern, read only');
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleDescription('Argument over each command');
  const shown = await hook(page);
  const selected = shown.diagram!.diagram.nodes.find((node) => node.id === shown.selected);
  expect(selected?.text.find((line) => line.role === 'identifier')?.text).toBe('G2');
});

test('Show G2 in the pattern, by keyboard, leaves the focus on the canvas with G2 selected (#877)', async ({ page }) => {
  await used(page, 'open_case', true, 9);
  await select(page, await drawn(page, 'G2'));
  // The link is the field before the identifier's.
  await page.getByTestId('element-identifier').focus();
  await page.keyboard.press('Shift+Tab');
  await expect(page.getByTestId('element-instance-open')).toBeFocused();
  // The canvas's name when it takes the focus: the pattern's, not the case's
  // it replaces, whose keys would act on the case.
  await page.locator('.af-canvas-host').evaluate((element) =>
    element.addEventListener('focus', () => element.setAttribute('data-focused-as', element.getAttribute('aria-label') ?? ''), { once: true }),
  );
  await page.keyboard.press('Enter');
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleName('GSN diagram of a pattern, read only');
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleDescription('Argument over each command');
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  const shown = await hook(page);
  expect(shown.diagram!.diagram.nodes.find((node) => node.id === shown.selected)?.text.find((line) => line.role === 'identifier')?.text).toBe('G2');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  await expect(page.locator('.af-canvas-host')).toHaveAttribute('data-focused-as', 'GSN diagram of a pattern, read only');
  // From there the keyboard goes on: Escape clears the selection.
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
});

test('A token left in an instance is a warning with no repair', async ({ page }) => {
  await used(page, 'open_case', true, 9);
  await select(page, await drawn(page, 'G2'));
  const statement = page.getByTestId('element-statement');
  await statement.fill('{command} checks its arguments and acts only on the open case.');
  await statement.press('ControlOrMeta+Enter');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await page.getByTestId('problem-counts').click();
  const left = problems(page).filter({ hasText: 'AF-GSN-033' });
  await expect(left).toHaveCount(1);
  await expect(left).toContainText('Goal G2 still holds {command}, a parameter of its pattern left unfilled.');
  await expect(left).toContainText('AF-GSN-033 · GSN3-PAT-014');
  await left.click();
  await expect(page.getByTestId('problem-repair')).toHaveCount(0);
});

test('The copy is removed from the Case Explorer only while no instance names it, as one undo step', async ({ page }) => {
  await used(page, 'open_case', false, 8);
  // G2 and C1 are instances: the copy stays, and says why.
  let item = await copyMenu(page);
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Instances use it');
  await page.keyboard.press('Escape');
  // The strategy taken away with what is under it: no instance is left.
  await select(page, await drawn(page, 'S1'));
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await counts(page))?.nodes).toBe(1);
  item = await copyMenu(page);
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  await item.click();
  await expect(status(page)).toContainText('Pattern Argument over each command removed.');
  await expect(copyRow(page)).toHaveCount(0);
  await expect(explorer(page).getByRole('treeitem', { name: /^Patterns/ })).toHaveCount(0);
  // One undo step brings it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(copyRow(page)).toBeVisible();
});

test('New Module… on the copy’s row adds a module of the case, as on the case’s rows, never inside the copy', async ({ page }) => {
  await used(page, 'open_case', false, 8);
  // The copy's own diagram shown, read only: still no module of it.
  await copyRow(page).click();
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleName('GSN diagram of a pattern, read only');
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleDescription('Argument over each command');
  const revision = (await hook(page))?.revision;
  await copyRow(page).click({ button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'New Module…' }).click();
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module New module added.');
  expect((await hook(page))?.revision).toBe(revision! + 1);
  // Beside the case's Main argument, a level above the copy's ShellArgument.
  const level = (name: RegExp) => explorer(page).getByRole('treeitem', { name }).getAttribute('aria-level');
  expect(await level(/^New module/)).toBe(await level(/^Main argument/));
  expect(Number(await level(/^New module/))).toBeLessThan(Number(await level(/^ShellArgument/)));
});

test('New Contract Module… counts the case’s modules, not the copy’s (#882, #1308)', async ({ page }) => {
  await used(page, 'open_case', false, 8);
  // The case has one module and the pattern's copy has its own: were the copy's counted, a
  // contract module could be made. It cannot, for want of a second module, from either row.
  for (const row of [copyRow(page), explorer(page).getByRole('treeitem', { name: /^Main argument/ })]) {
    await row.click({ button: 'right' });
    const item = page.getByRole('menu').getByRole('menuitem', { name: 'New Contract Module…' });
    await expect(item).toHaveAttribute('aria-disabled', 'true');
    await expect(item).toContainText('A contract needs two modules to relate');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);
  }
});
