// Connecting an element that exists (#1324): Connect Child… on a Goal or a
// Strategy marks what can go under it and a click draws the line, its kind
// following from the child (W96); Connect to Parent… on an element joined
// to nothing (W47). In the whole case, an element of another module is cited
// by a new away element of the parent's module, or by one joined to nothing
// that is there already (W60). Where either line is allowed (an away goal),
// the line is asked each time. Choose from list… is the keyboard's way.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';
import { toPage } from './canvasPoint';

const SAMPLE = 'modular-public.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const banner = (page: Page) => page.locator('.af-move-banner');
const revision = async (page: Page) => (await hook(page))?.revision;
const dialog = (page: Page) => page.getByRole('dialog');
const problems = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');

async function opened(page: Page, sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
}

async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return { x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY };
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

/** The lines drawn under `from`, as `to:kind`, sorted. */
async function linesUnder(page: Page, from: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.edges
    .filter((edge) => edge.from === from && edge.kind !== 'challenge')
    .map((edge) => `${edge.to}:${edge.kind}`)
    .sort();
}

/** The away elements drawn that cite `cited`'s identifier. */
async function awaysOf(page: Page, identifier: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.filter((node) => node.away && node.text.some((line) => line.role === 'identifier' && line.text === identifier)).map((node) => node.id);
}

async function startConnectChild(page: Page, parent: string) {
  const menu = await menuOf(page, parent);
  await menu.getByRole('menuitem', { name: 'Connect Child…' }).click();
  await expect(banner(page)).toBeVisible();
}

/** Removes the line of `relationship` into `to` from its menu. */
async function removeLine(page: Page, relationship: string, to: string) {
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points.slice(-2);
  const at = await toPage(page, { x: (a!.x + b!.x) / 2, y: (a!.y + b!.y) / 2 });
  const before = await revision(page);
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Remove Line' }).click();
  await expect.poll(() => revision(page)).toBe(before! + 1);
}

/** Removes the node `id` from its menu. */
async function removeNode(page: Page, id: string) {
  const before = await revision(page);
  const menu = await menuOf(page, id);
  await menu.getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => revision(page)).toBe(before! + 1);
}

test('Connect Child… marks what can go under a goal; a click on a solution of another module cites it by a new away solution', async ({ page }) => {
  await opened(page);
  await startConnectChild(page, 'G1');
  await expect(banner(page)).toContainText('Connecting a child to G1: click the child.');
  await expect(banner(page).getByRole('button')).toHaveText(['Choose from list…', 'Cancel connecting']);
  // What is not marked says why, and the choice stays: BC1 is not published by its interface.
  await click(page, 'BC1');
  await expect(status(page)).toHaveText(/^Nothing changed\./);
  await expect(banner(page)).toBeVisible();
  expect(await revision(page)).toBe(1);

  const before = (await hook(page)).diagram!.diagram.nodes.length;
  await click(page, 'SSn1');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(banner(page)).toBeHidden();
  await expect(status(page)).toHaveText(/^Away Solution SSn1 of module Steering added\./);
  const state = await hook(page);
  expect(state.diagram!.diagram.nodes.length).toBe(before + 1);
  const made = state.selected!;
  expect(state.diagram!.diagram.nodes.find((node) => node.id === made)?.away).not.toBeNull();
  expect(await linesUnder(page, 'G1')).toContain(`${made}:supportedBy`);

  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  expect((await hook(page)).diagram!.diagram.nodes.length).toBe(before);
});

test('an element of the same module is connected under the parent too, by the line its kind takes', async ({ page }) => {
  await opened(page);
  await startConnectChild(page, 'BG1');
  await click(page, 'BSn1');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Solution BSn1 is now also under BG1.');
  expect(await linesUnder(page, 'BG1')).toContain('BSn1:supportedBy');
  expect((await hook(page)).selected).toBe('BSn1');
});

test('an away goal is asked which line, each time', async ({ page }) => {
  await opened(page);
  // away_steering, under G1, cites SG1: SG1 is there already (AF-EDIT-019).
  // Removed, a new away goal cites it, and either line is allowed.
  await removeNode(page, 'away_steering');
  await startConnectChild(page, 'G1');
  await click(page, 'SG1');
  const question = page.getByRole('menu', { name: /^Join SG1 to G1$/ });
  await expect(question).toBeVisible();
  await expect(question.getByRole('menuitem')).toHaveText(['In support', 'As context']);
  expect(await revision(page)).toBe(2);
  // Escape gives up the question, and the choice stays.
  await page.keyboard.press('Escape');
  await expect(question).toBeHidden();
  await expect(banner(page)).toBeVisible();

  await click(page, 'SG1');
  await page.getByRole('menu', { name: /^Join SG1 to G1$/ }).getByRole('menuitem', { name: 'As context' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  const made = (await hook(page)).selected!;
  expect(await linesUnder(page, 'G1')).toContain(`${made}:inContextOf`);
  expect(await awaysOf(page, 'SG1')).toEqual([made]);
});

test('the last line to an away goal removed: it stays, Problems warns, and it is reused rather than cited again', async ({ page }) => {
  await opened(page);
  await removeLine(page, 'inf_vehicle', 'away_steering');
  expect((await hook(page)).diagram!.diagram.nodes.some((node) => node.id === 'away_steering')).toBe(true);
  await page.getByTestId('problem-counts').click();
  const warned = problems(page).filter({ hasText: 'AF-GSN-036' });
  await expect(warned).toHaveCount(1);
  await expect(warned).toContainText('is an away element joined to nothing');

  const before = (await hook(page)).diagram!.diagram.nodes.length;
  await startConnectChild(page, 'G1');
  await click(page, 'SG1');
  await page.getByRole('menu', { name: /^Join SG1 to G1$/ }).getByRole('menuitem', { name: 'In support' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  expect((await hook(page)).diagram!.diagram.nodes.length).toBe(before);
  expect(await linesUnder(page, 'G1')).toContain('away_steering:supportedBy');
  await expect(status(page)).toHaveText(/is now under G1\.$/);
  await expect(problems(page).filter({ hasText: 'AF-GSN-036' })).toHaveCount(0);
});

test('Connect to Parent… on an away goal joined to nothing asks the line, and the repair removes it', async ({ page }) => {
  await opened(page);
  await removeLine(page, 'inf_vehicle', 'away_steering');
  let menu = await menuOf(page, 'away_steering');
  await expect(menu.getByRole('menuitem', { name: 'Connect to another parent…' })).toHaveCount(0);
  await menu.getByRole('menuitem', { name: 'Connect to Parent…' }).click();
  await expect(banner(page)).toContainText('click its parent.');
  // The keyboard's route on the canvas: the parent's menu, Connect here, then the question.
  menu = await menuOf(page, 'G1');
  await menu.getByRole('menuitem', { name: /^Connect .* here$/ }).click();
  await page.getByRole('menu', { name: /to G1$/ }).getByRole('menuitem', { name: 'As context' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  // The question came after the menu it was asked from: the focus is the canvas's, not lost.
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  expect(await linesUnder(page, 'G1')).toContain('away_steering:inContextOf');

  // Taken back: the warning's repair removes the away element.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);
  await page.getByTestId('problem-counts').click();
  await problems(page).filter({ hasText: 'AF-GSN-036' }).click();
  const repair = page.getByTestId('problem-repair').getByRole('button');
  await expect(repair).toHaveText('Remove SG1');
  await repair.click();
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === 'away_steering')).toBe(false);
});

test('Move… on an away goal joined to nothing asks which line, from the menu and after a drag (#1757)', async ({ page }) => {
  await opened(page);
  await removeLine(page, 'inf_vehicle', 'away_steering');
  const question = page.getByRole('menu', { name: /to G1$/ });
  const menu = await menuOf(page, 'away_steering');
  await menu.getByRole('menuitem', { name: 'Move…' }).click();
  await expect(banner(page)).toBeVisible();
  await click(page, 'G1');
  await question.getByRole('menuitem', { name: 'As context' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  expect(await linesUnder(page, 'G1')).toContain('away_steering:inContextOf');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);

  // The two in the middle, then zoomed in until their text is readable,
  // where a press on one may drag it.
  const box = (await canvas(page).boundingBox())!;
  const [left, right] = [await nodeCentre(page, 'G1'), await nodeCentre(page, 'away_steering')];
  const corner = { x: box.x + box.width / 2, y: box.y + box.height - 20 };
  await page.mouse.move(corner.x, corner.y);
  await page.mouse.down();
  await page.mouse.move(corner.x + box.x + box.width / 2 - (left.x + right.x) / 2, corner.y, { steps: 5 });
  await page.mouse.up();
  const zoom = page.getByRole('button', { name: 'Zoom in' });
  while ((await hook(page)).viewport!.scale < 0.6) {
    const before = (await hook(page)).viewport!.scale;
    await zoom.click();
    await expect.poll(async () => (await hook(page)).viewport!.scale).toBeGreaterThan(before);
  }
  const from = await nodeCentre(page, 'away_steering');
  const to = await nodeCentre(page, 'G1');
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move((from.x + to.x) / 2, (from.y + to.y) / 2, { steps: 5 });
  await page.mouse.move(to.x, to.y, { steps: 5 });
  await page.mouse.up();
  await question.getByRole('menuitem', { name: 'In support' }).click();
  await expect.poll(() => revision(page)).toBe(5);
  expect(await linesUnder(page, 'G1')).toContain('away_steering:supportedBy');
});

test('Choose from list… connects with the keyboard, the line asked where either is allowed', async ({ page }) => {
  await opened(page);
  // Nothing under G1 cites SG1 once away_steering is removed.
  await removeNode(page, 'away_steering');
  await startConnectChild(page, 'G1');
  await banner(page).getByRole('button', { name: 'Choose from list…' }).click();
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByRole('heading')).toHaveText('Connect a child to G1');
  const filter = dialog(page).getByTestId('connect-filter');
  await expect(filter).toBeFocused();
  const rows = dialog(page).getByTestId('connect-elements').locator('tbody [role="row"]');
  // Only what may go under it: no unpublished context.
  await expect(rows.filter({ hasText: 'BC1' })).toHaveCount(0);

  // SG1 asks the line: Enter goes to the question until it is answered.
  await page.keyboard.type('SteeringSafe');
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('SG1');
  await expect(dialog(page).getByTestId('connect-join')).toBeVisible();
  await expect(dialog(page).getByRole('radio', { checked: true })).toHaveCount(0);
  await page.keyboard.press('Enter');
  await expect(dialog(page).getByRole('radio', { name: 'In support' })).toBeFocused();
  expect(await revision(page)).toBe(2);
  await page.keyboard.press('Space');
  await dialog(page).getByTestId('connect-confirm').click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(dialog(page)).toBeHidden();
  await expect(banner(page)).toBeHidden();
  // The focus goes to the canvas that shows what was made, not where the banner was.
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  const made = (await hook(page)).selected!;
  expect(await linesUnder(page, 'G1')).toContain(`${made}:supportedBy`);
  expect(await awaysOf(page, 'SG1')).toEqual([made]);

  // A solution takes its line: Enter in the filter connects it.
  await startConnectChild(page, 'G1');
  await banner(page).getByRole('button', { name: 'Choose from list…' }).click();
  await page.keyboard.type('SSn1');
  // A solution's line is shown in its row: nothing to ask. SG1, under G1
  // now, is there already, so no row asks and no line is offered to choose.
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('In support');
  await expect(dialog(page).getByRole('radio')).toHaveCount(0);
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(status(page)).toHaveText(/^Away Solution SSn1 of module Steering added\./);
});

test('where only one line is allowed, it is drawn with no question', async ({ page }) => {
  // A module reference joined to nothing, under a Strategy: context is the one line a Strategy takes from it.
  await opened(page, 'modular-references.sacm.xmi');
  await removeLine(page, 'ctx_strategy', 'ref_braking_context');
  const menu = await menuOf(page, 'ref_braking_context');
  await menu.getByRole('menuitem', { name: 'Connect to Parent…' }).click();
  await expect(banner(page)).toContainText('click its parent.');
  await click(page, 'S1');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByRole('menu')).toHaveCount(0);
  await expect(status(page)).not.toContainText('AF-EDIT-049');
  expect(await linesUnder(page, 'S1')).toContain('ref_braking_context:inContextOf');
});
