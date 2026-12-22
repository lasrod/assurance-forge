// A new case (W51): from the welcome page and from File ▸ New Case, a case
// with one top-level Goal, G1, and no file. The user builds under G1; Save
// downloads it under the new case's name, and what it downloads opens again.
// A case with changes not saved is asked about first, as opening a file is.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { wait } from './waits';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';
// Not `.sacm.xmi`: a system associates a file by its last extension (NC6).
const NAME = 'New case.sacm';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const welcome = (page: Page) => page.getByTestId('welcome');
/** What the diagram holds, in view or not. */
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? { nodes: diagram.diagram.nodes.length, edges: diagram.diagram.edges.length } : null;
};

async function fileMenu(page: Page, item: string) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: item, exact: true }).click();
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

/** The new case's one Goal: drawn, alone, as G1. */
async function oneGoal(page: Page): Promise<string> {
  // The first diagram waits for the measured faces, the Japanese ones too.
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  const nodes = (await hook(page)).diagram!.diagram.nodes;
  return nodes[0]!.id;
}

/** Adds a Strategy under `goal` from its menu. */
async function addStrategy(page: Page, goal: string) {
  const point = await nodeCentre(page, goal);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toHaveAccessibleName('Goal G1');
  await menu.getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 2, edges: 1 });
  await expect(status(page)).toHaveText('Strategy S1 added.');
}

test('New case on the welcome page opens a case of one goal, G1, which the user builds under and saves', async ({ page }) => {
  await page.goto('/');
  await expect(welcome(page)).toBeVisible();
  // Among the user's own work, after the example and the agent (#1486).
  await expect(welcome(page).getByRole('button')).toContainText(['Explore an example', 'Connect an AI agent…', 'New case', 'Open a file…', 'New pattern…']);
  // No sentence under it (W2 of the UI text plan).
  await expect(welcome(page)).not.toContainText('It has no file until you save it.');
  // The browser keeps Ctrl+N for a window of its own: none is offered.
  await expect(welcome(page).getByRole('button', { name: 'New case' })).not.toHaveAttribute('aria-keyshortcuts');

  await welcome(page).getByRole('button', { name: 'New case' }).click();
  const goal = await oneGoal(page);
  await expect(welcome(page)).toBeHidden();
  // Its problems are information only, so the Problems tab shows no count.
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 0 warnings');
  // Its dock is closed: its rail's button carries the tab's name.
  await expect(page.getByRole('button', { name: 'Problems', exact: true })).toBeVisible();
  // Named until it is saved; nothing to lose yet.
  await expect(page).toHaveTitle(`${NAME} – Assurance Forge`);
  await expect(page.getByTestId('modified')).toHaveCount(0);
  // The packages are named in the interface's words.
  const explorer = page.getByRole('region', { name: 'Case Explorer' });
  await expect(explorer).toContainText('New assurance case');
  await expect(explorer).toContainText('Main argument');

  // Ready to type (#1449): G1 is selected and its statement has the focus, empty: its text is the author's.
  await expect.poll(async () => (await hook(page))?.selected).toBe(goal);
  await expect(page.getByTestId('element-identifier')).toHaveValue('G1');
  await expect(page.getByTestId('element-name')).toHaveValue('');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  await expect(page.getByTestId('element-statement')).toBeFocused();
  const point = await nodeCentre(page, goal);
  await page.mouse.click(point.x, point.y);

  await addStrategy(page, goal);
  await expect(page).toHaveTitle(`● ${NAME} – Assurance Forge`);
  // The node added is selected, its details shown (#1449).
  await expect(page.getByTestId('element-identifier')).toHaveValue('S1');

  // Save downloads it under its name, and what it downloads opens again.
  const [download] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Control+s')]);
  expect(download.suggestedFilename()).toBe(NAME);
  const text = readFileSync((await download.path())!, 'utf8');
  expect(text).toContain('<sacm:AssuranceCasePackage');
  expect(text).toContain('<argumentPackage');
  expect(text).toContain('content="G1"');
  expect(text).toContain('content="S1"');
  await expect(page).toHaveTitle(`${NAME} – Assurance Forge`);
  await page.getByTestId('open-file').setInputFiles({ name: 'again.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect(page).toHaveTitle('again.sacm.xmi – Assurance Forge');
  await expect.poll(() => counts(page)).toEqual({ nodes: 2, edges: 1 });
});

test('File ▸ New Case asks first about changes not saved, then replaces the case open', async ({ page }) => {
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // No shortcut shown in the browser's menu.
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  const item = page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'New Case', exact: true });
  await expect(item).toHaveText('New Case');
  await page.keyboard.press('Escape');

  // A change to the sample: New Case asks before it is lost.
  const top = await nodeCentre(page, 'cl_top');
  await page.mouse.click(top.x, top.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect(page.getByTestId('modified')).toBeVisible();

  await fileMenu(page, 'New Case');
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toHaveAccessibleName(`Save the changes to ${SAMPLE}?`);
  // A destructive confirmation starts on the choice that loses nothing (DATUM 0.4.0-rc.11, #1174).
  await expect(dialog.getByRole('button', { name: 'Cancel' })).toBeFocused();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);

  await fileMenu(page, 'New Case');
  await dialog.getByRole('button', { name: 'Don’t save' }).click();
  const goal = await oneGoal(page);
  await expect(page).toHaveTitle(`${NAME} – Assurance Forge`);
  await addStrategy(page, goal);

  // Undo takes the Strategy back, to the new case as it opened: nothing to lose.
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
  await expect(page).toHaveTitle(`${NAME} – Assurance Forge`);
  // Closed with nothing to lose, it asks nothing, and is not a recent file.
  await fileMenu(page, 'Close');
  await expect(page.getByRole('alertdialog')).toBeHidden();
  await expect(welcome(page)).toBeVisible();
  await expect(welcome(page)).not.toContainText(NAME);
});

test('a new case is named in Japanese when the interface is', async ({ page }) => {
  await page.goto('/?lang=ja');
  await welcome(page).getByRole('button', { name: '新しいケース' }).click();
  await oneGoal(page);
  await expect(page).toHaveTitle('新しいケース.sacm – Assurance Forge');
  await expect(page.getByRole('region', { name: 'ケースエクスプローラー' })).toContainText('新しいアシュアランスケース');
  await page.getByRole('menuitem', { name: 'ファイル', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'ファイル' }).getByRole('menuitem', { name: '新しいケース', exact: true })).toBeVisible();
  await page.keyboard.press('Escape');
  // Saved under that name, as .sacm.
  const [download] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Control+s')]);
  expect(download.suggestedFilename()).toBe('新しいケース.sacm');
});

test('a text being typed when New Case is chosen is applied, and asked about before it is lost', async ({ page }) => {
  // The text's answer comes late, as the desktop's can.
  await page.goto(`/?sample=${SAMPLE}&slowTexts=400`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const top = await nodeCentre(page, 'cl_top');
  await page.mouse.click(top.x, top.y);
  // Typed, not applied: the menu's click leaves the field, which sends it.
  await page.getByTestId('element-name').fill('Braking is safe');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'New Case', exact: true }).click();
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toHaveAccessibleName(`Save the changes to ${SAMPLE}?`);
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);
  expect((await hook(page))?.revision).toBe(2);
});
