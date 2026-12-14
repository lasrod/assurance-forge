// "Checking…" comes and goes over a list being made again without moving the
// buttons beside or under it (#1258): a button that says why it waits stays
// under the pointer that came to read it. Nor does it move a table with no bar
// over it, and the rows keep their contrast meanwhile (#1264).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { wait } from './waits';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const SLOW = 1500;
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, width: number, language = 'en', more = '') {
  await page.setViewportSize({ width, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&lang=${language}&slowChecks=${SLOW}${more}`);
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

const NAMES = { problems: 'Problems', glossary: 'Glossary', evidence: 'Evidence', cse: 'Claims and evidence' } as const;

/** Shows a panel of the bottom dock: by its button there, or the Claims and evidence one by the View menu, which shows it as it adds it. */
async function shown(page: Page, id: keyof typeof NAMES) {
  if (id === 'cse') {
    await page.getByRole('menuitem', { name: 'View', exact: true }).click();
    await page.getByRole('menuitemcheckbox', { name: NAMES.cse, exact: true }).click();
    await page.keyboard.press('Escape');
  } else if (id === 'problems') await page.getByTestId('problem-counts').click();
  else await page.getByRole('button', { name: NAMES[id], exact: true }).click();
  await expect(page.getByRole('tab', { name: NAMES[id] })).toHaveAttribute('aria-selected', 'true');
}

for (const id of ['evidence', 'cse'] as const) {
  test(`${id}: the note moves neither the table's head nor its rows, and is in sight`, async ({ page }) => {
    test.slow();
    await opened(page, 1280);
    await selectG3(page);
    await shown(page, id);
    const panel = page.getByTestId(`${id}-panel`);
    await expect(panel.getByRole('row').nth(1)).toBeVisible();
    await unmoved(page, [panel.getByRole('columnheader').first(), panel.getByRole('row').nth(1), panel.getByRole('row').last()]);
  });
}

/** axe-core's contrast findings in `selector`, as what each is of and its ratio. */
async function lowContrast(page: Page, selector: string) {
  return page.evaluate(async (within) => {
    const axe = (window as unknown as { axe: { run: (context: string, options: object) => Promise<{ violations: { nodes: { target: string[]; any: { data: { contrastRatio: number } }[] }[] }[]; passes: { nodes: unknown[] }[] }> } }).axe;
    const result = await axe.run(within, { runOnly: { type: 'rule', values: ['color-contrast'] } });
    return { low: result.violations.flatMap((each) => each.nodes.map((node) => `${node.target.join(' ')} ${node.any[0]?.data.contrastRatio}`)), read: result.passes.flatMap((each) => each.nodes).length };
  }, selector);
}

for (const theme of ['light', 'dark'] as const) {
  for (const id of ['problems', 'glossary', 'evidence', 'cse'] as const) {
    test(`${id}: what is being checked can be read, in the ${theme} theme (WCAG 1.4.3)`, async ({ page }) => {
      test.slow();
      await opened(page, 1280, 'en', `&theme=${theme}`);
      await page.addScriptTag({ path: AXE });
      await selectG3(page);
      await shown(page, id);
      await edit(page);
      const quiet = page.locator('.af-checking').filter({ visible: true }).first();
      await expect(quiet).toBeVisible({ timeout: wait(3 * SLOW) });
      const { low, read } = await lowContrast(page, '.af-checking');
      // Still being checked as axe was done: it read what it was to read.
      await expect(quiet).toBeVisible();
      expect(read).toBeGreaterThan(0);
      expect(low).toEqual([]);
    });
  }
}
