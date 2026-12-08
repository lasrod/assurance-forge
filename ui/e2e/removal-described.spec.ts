// Removing a premise of a relationship that says more than "these support
// that" (W18 of the mapping record, #929): a described inference keeps its
// description and the removal says so; a declared one refuses the removal,
// and the menu says why.

import { expect, test, type Page } from '@playwright/test';
import { consequence, menuReason } from './patterns';

const SAMPLE = 'removal-described.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page)).revision;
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
  const said = 'Goal G3 removed. The support of G1 keeps its description, which may still name what was removed.';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => drawn(page, 'G3')).toBe(true);
});

test('a premise of a declared inference is not removed, and the menu says why', async ({ page }) => {
  await opened(page);
  const item = (await menuOf(page, 'G6')).getByRole('menuitem', { name: 'Remove' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await item.click({ force: true });
  await expect((await menuReason(item)).shown).toContainText('a declaration of the line');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  expect(await revision(page)).toBe(1);
});
