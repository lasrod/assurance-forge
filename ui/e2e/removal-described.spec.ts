// Removing a premise of a relationship that says more than "these support
// that" (W18 of the mapping record, #929): a described inference keeps its
// description and the removal says so; a declared one refuses the removal,
// and the status says why. A move asks the same (W25, #937).

import { expect, test, type Page } from '@playwright/test';
import { consequence } from './patterns';

const SAMPLE = 'removal-described.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;
const drawn = async (page: Page, id: string) => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === id);

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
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

test('removing a premise of a described inference keeps its description and says so', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'G3')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => drawn(page, 'G3')).toBe(false);
  const said = 'Goal G3 removed. The relationship to G1 keeps its description, which may still name what was removed.';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => drawn(page, 'G3')).toBe(true);
});

test('a premise of a declared inference is not removed, and the status says why', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toContainText('is declared assumed');
  expect(await revision(page)).toBe(1);
  expect(await drawn(page, 'G6')).toBe(true);
});

/** Starts Move… on `id`, then clicks the node `to`. */
async function moveUnder(page: Page, id: string, to: string) {
  await (await menuOf(page, id)).getByRole('menuitem', { name: 'Move…' }).click();
  await expect(page.locator('.af-move-banner')).toBeVisible();
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === to)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
}

// #937: a move asks what a removal asks of the line it takes a premise out of.
test('moving a premise out of a described inference keeps its description and says so', async ({ page }) => {
  await opened(page);
  await moveUnder(page, 'G3', 'G4');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText(
    'Goal G3 moved under G4. The relationship to G1 keeps its description, which was written for the premises it had before.',
  );
  // To the top level too, where its line is left behind.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await (await menuOf(page, 'G3')).getByRole('menuitem', { name: 'Move…' }).click();
  await page.locator('.af-move-banner').getByRole('button', { name: 'Move G3 to the top level' }).click();
  await expect.poll(() => revision(page)).toBe(4);
  await expect(status(page)).toHaveText(
    'Goal G3 moved to the top level. The relationship to G1 keeps its description, which was written for the premises it had before.',
  );
});

test('a premise of a declared inference is not moved out of it, and the status says why', async ({ page }) => {
  await opened(page);
  await moveUnder(page, 'G6', 'G1');
  await expect(status(page)).toContainText('is declared assumed');
  expect(await revision(page)).toBe(1);
  expect((await hook(page)).diagram!.diagram.edges.some((edge) => edge.from === 'G4' && edge.to === 'G6')).toBe(true);
});

// Screenshots for the pull request, in test-results/929/, not committed.
test('screenshots of the refusal, the described case and the way that is allowed', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'screenshots are taken in Chromium');
  const shot = (name: string) => page.screenshot({ path: `test-results/929/${name}.png` });
  await opened(page);
  await shot('1-argument');
  // The declaration is not drawn (E6): the Problems panel names it.
  await page.getByTestId('problem-counts').click();
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'AF-VIEW-008' }).first()).toBeVisible();
  await shot('1b-problems-declaration');
  await page.getByTestId('problem-counts').click();
  const menu = await menuOf(page, 'G6');
  await shot('2-menu-remove');
  await menu.getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toContainText('is declared assumed');
  await shot('3-refused-en');

  await opened(page, 'ja');
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: '削除' }).click();
  expect(await revision(page)).toBe(1);
  await shot('3-refused-ja');

  // Allowed: the whole declared relationship goes with its conclusion.
  await opened(page);
  await (await menuOf(page, 'G4')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => drawn(page, 'G6')).toBe(false);
  await shot('5-allowed-remove-conclusion');

  // Reopening the same sample after a removal can ask to restore it.
  // Undo the removal here so the next picture starts with all six nodes.
  await page.getByTestId('status-undo').click();
  await expect.poll(() => drawn(page, 'G6')).toBe(true);
  await (await menuOf(page, 'G3')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => drawn(page, 'G3')).toBe(false);
  await shot('6-described-kept');
});
