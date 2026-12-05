// Element Properties changes the element it shows, and only once it shows the
// one selected (#737). In a build that holds the core's worker in every
// derived read (`slowChecks`), as a long check holds the core, the details of
// a node just picked come late: until they do, the panel still shows the node
// selected before, and nothing in it can be typed in or clicked, so nothing
// typed for the node picked goes to the one left.

import { expect, test, type Page } from '@playwright/test';

// Each derived read holds the core this long.
const SLOW = 1000;
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const row = (page: Page, identifier: string) =>
  page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(`\\b${identifier}\\b`) });
const sent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).map((call) => `${call.lane}:${call.method}`));

/** Every read the page shows is of the revision on screen. */
async function settled(page: Page, at: number) {
  await expect
    .poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: 20 * SLOW })
    .toEqual({ problems: at, evidence: null, glossary: at, termUses: at });
}

/** A node's centre on the page, from the diagram as drawn. */
async function nodeCentre(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

/**
 * The core sample, slowed, with cl_sub_2 selected and renamed First: the
 * checks of revision 2 are being made, the first of them sent, so the
 * details of a node picked now wait behind it.
 */
async function checking(page: Page) {
  await page.goto(`/?sample=${SAMPLE}&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await settled(page, 1);
  await row(page, 'cl_sub_2').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  const name = page.getByTestId('element-name');
  await name.fill('First');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => sent(page), { intervals: [10] }).toContain('second:problems');
}

/** Types `name` into Element Properties' name at once, and applies it. */
async function rename(page: Page, name: string) {
  const field = page.getByTestId('element-name');
  await field.fill(name);
  await field.press('Enter');
}

/** Both names once every read is of revision `at`: the navigator's rows. */
async function names(page: Page, at: number) {
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(at);
  await settled(page, at);
  await expect(row(page, 'cl_sub_2')).toContainText('First');
  await expect(row(page, 'cl_sub_1')).toContainText('Second');
}

test('a name typed at once after a node is picked in the navigator goes to that node, not to the one shown before it', async ({ page }) => {
  await checking(page);
  await row(page, 'cl_sub_1').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
  // The name typed is the node picked's, and the panel shows it.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1');
  await expect(page.getByTestId('element-name')).toHaveValue('Second');
});

test('a name typed at once after a node is picked on the diagram goes to that node', async ({ page }) => {
  await checking(page);
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
});

test('until the details of the node picked are shown, the panel showing the node before it is read-only and its undeveloped mark cannot be changed', async ({ page }) => {
  await checking(page);
  await row(page, 'cl_sub_1').click();
  // cl_sub_2's details, still shown: nothing in them can be changed.
  const properties = page.getByTestId('element-properties');
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await expect(properties).toHaveAttribute('aria-busy', 'true');
  for (const field of ['element-identifier', 'element-name', 'element-statement']) await expect(page.getByTestId(field)).not.toBeEditable();
  // Its stale undeveloped mark, which a click would clear: the click does nothing.
  const mark = page.getByTestId('element-undeveloped').getByRole('checkbox');
  await expect(mark).toBeChecked();
  await mark.click({ force: true });
  // Once cl_sub_1's details come, they are shown and can be changed.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1', { timeout: 20 * SLOW });
  await expect(properties).not.toHaveAttribute('aria-busy');
  await expect(page.getByTestId('element-name')).toBeEditable();
  await settled(page, 2);
  expect(await revision(page)).toBe(2);
  await row(page, 'cl_sub_2').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2', { timeout: 20 * SLOW });
  await expect(page.getByTestId('element-type')).toHaveText('Goal, undeveloped');
});
