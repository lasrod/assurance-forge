// A premise added to, or taken out of, a relationship with a description
// (#944): a Goal added under a Strategy (W3) and the repair of an
// Assumption joined by support (W27) keep the description, and the status
// line says so, as a move and a connection say it (#937).

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'description-kept.sacm.xmi';
const KEPT = 'The relationship to {to} keeps its description, which was written for the premises it had before.';
const KEPT_JA = '{to} への関係は説明を保持していますが、その説明は変更前の前提について書かれたものです。';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page)).revision;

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

test('a Goal added under a Strategy whose inference has a description says it keeps it', async ({ page }) => {
  await opened(page);
  await (await menuOf(page, 'S1')).getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText(`Goal G5 added. ${KEPT.replace('{to}', 'G1')}`);
  // A Goal added under a Goal starts a relationship of its own: nothing kept.
  await (await menuOf(page, 'G4')).getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Goal G6 added.');
});

test('the repair of an assumption joined by a described support line says the line keeps its description', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').getByRole('button').click();
  const rows = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await rows.filter({ hasText: 'AF-GSN-004' }).click();
  const repair = page.getByTestId('problem-repair').getByRole('button');
  await expect(repair).toHaveText('Join A1 as context');
  await repair.click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText(`Assumption A1 joined as context. ${KEPT.replace('{to}', 'G3')}`);
});

test('both are said in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await (await menuOf(page, 'S1')).getByRole('menuitem', { name: 'ゴールを追加', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText(KEPT_JA.replace('{to}', 'G1'));
  await page.getByTestId('problem-counts').getByRole('button').click();
  await page.getByRole('listbox', { name: '問題' }).getByRole('option').filter({ hasText: 'AF-GSN-004' }).click();
  await page.getByTestId('problem-repair').getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toContainText(KEPT_JA.replace('{to}', 'G3'));
});
