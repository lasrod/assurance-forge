// A removal that would delete what XMI metadata names is refused, and says
// why in the status line (#799): libSACM refuses to leave an `xmi:Add`'s
// `addition` naming nothing (LIB-EDIT-026), so the core refuses it first
// (AF-EDIT-089), and the file is not changed. A node no metadata names is
// removed as before.

import { readFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const nodes = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.length;

/** The core sample with `<xmi:Add addition="ev_1"/>` at the top of the file. */
function named(): string {
  const sample = readFileSync('../testdata/sacm/sacm_example_core_argument.sacm.xmi', 'utf8');
  const root = sample.indexOf('<sacm:AssuranceCasePackage');
  expect(root).toBeGreaterThan(0);
  return `<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001"><xmi:Add addition="ev_1"/>${sample.slice(root)}</xmi:XMI>`;
}

async function opened(page: Page, language: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?theme=light&lang=${language}`);
  await page.getByTestId('open-file').setInputFiles({ name: 'named.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(named()) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
}

/** The centre of the node `id` on the page. */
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

/** Opens the menu of a node by a right-click on it. */
async function menuOf(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

const refused = 'Nothing changed. XMI metadata in the file names what this would delete, so it stays.';

test('a node XMI metadata names is not removed, and the status line says why', async ({ page }) => {
  await opened(page, 'en');
  const revision = (await hook(page))?.revision;
  const before = await nodes(page);
  await (await menuOf(page, 'ev_1')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toHaveText(refused);
  expect((await hook(page))?.revision).toBe(revision);
  expect(await nodes(page)).toBe(before);
  // A node it does not name goes as before.
  await (await menuOf(page, 'cl_assumption_1')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => nodes(page)).toBe(before - 1);
});

test('Delete on a node XMI metadata names says the same, and nothing changes', async ({ page }) => {
  await opened(page, 'en');
  const revision = (await hook(page))?.revision;
  const before = await nodes(page);
  await expect(status(page)).not.toHaveText(refused);
  const point = await nodeCentre(page, 'ev_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_1');
  await page.keyboard.press('Delete');
  await expect(status(page)).toHaveText(refused);
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect((await hook(page))?.revision).toBe(revision);
  expect(await nodes(page)).toBe(before);
});

test('in Japanese, the reason is said in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await (await menuOf(page, 'ev_1')).getByRole('menuitem', { name: '削除', exact: true }).click();
  await expect(status(page)).toContainText('ファイル内の XMI メタデータが削除される要素を参照しているため、変更できません。');
});
