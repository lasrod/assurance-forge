// "Checking…" comes and goes over a list being made again without moving the
// buttons beside or under it (#1258): a button that says why it waits stays
// under the pointer that came to read it.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { wait } from './waits';

const SLOW = 1500;
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, width: number, language = 'en') {
  await page.setViewportSize({ width, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&lang=${language}&slowChecks=${SLOW}`);
  await expect.poll(async () => (await hook(page))?.revision, { timeout: wait(20 * SLOW) }).toBe(1);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: wait(20 * SLOW) }).toMatchObject({ problems: 1, glossary: 1, termUses: 1 });
}

/** Renames G3, which makes every list again: revision 2. */
async function edit(page: Page) {
  const name = page.getByTestId('element-name');
  await name.fill('Renamed');
  await name.press('Enter');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
}

async function selectG3(page: Page) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'G3')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue('G3');
}

/** Where each of `buttons` is, before the lists are made again and while they are. */
async function unmoved(page: Page, buttons: Locator[]) {
  const places = () => Promise.all(buttons.map((button) => button.boundingBox()));
  const before = await places();
  await edit(page);
  const note = page.getByTestId('checking-note').filter({ visible: true });
  await expect(note).toBeVisible({ timeout: wait(3 * SLOW) });
  expect(await places()).toEqual(before);
  await expect(note).toHaveCount(0, { timeout: wait(20 * SLOW) });
  expect(await places()).toEqual(before);
}

for (const [width, language] of [
  [1280, 'en'],
  [1024, 'en'],
  // Where the filters all but fill their row.
  [830, 'en'],
  [758, 'ja'],
  [1280, 'ja'],
] as const) {
  test(`Glossary: the note moves neither action, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.getByRole('button', { name: language === 'en' ? 'Glossary' : '用語集', exact: true }).click();
    await unmoved(page, [page.getByTestId('glossary-add'), page.getByTestId('glossary-remove')]);
  });

  test(`Problems: the note moves neither the filters nor the list, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.getByTestId('problem-counts').click();
    const panel = page.locator('.af-problems-panel');
    await unmoved(page, [panel.getByRole('toolbar').getByRole('button').first(), panel.getByRole('toolbar').getByRole('button').last(), panel.getByRole('listbox')]);
  });

  test(`Review: the note moves neither its buttons nor what is under them, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.locator('[data-workspace-rail-view="review"]').click();
    await unmoved(page, [page.getByTestId('review-view'), page.getByTestId('review-propose-new'), page.getByTestId('review-panel').locator(':scope > *').nth(1)]);
  });
}
