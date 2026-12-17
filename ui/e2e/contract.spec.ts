// The to-be-supported-by-contract decorator (R29 and W70 of the mapping
// record; M9 of the modular plan, MX18): drawn under a goal in place of the
// undeveloped mark, said in Element Properties, set and cleared from a goal's
// menu, replacing the undeveloped mark it excludes, and taken back by one
// undo; not offered on a supported goal; and a marked goal that is supported
// in its module an error under GSN3-MOD-013, with no repair.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular-contract.sacm.xmi';
const CHECKS = 'modular-contract-checks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;
const problems = (page: Page, name = 'Problems') => page.getByRole('listbox', { name }).getByRole('option');

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** A click on the node's centre, as drawn: right for its menu, which is answered. */
async function clickNode(page: Page, id: string, button: 'left' | 'right' = 'left') {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button,
  });
}

async function menuOf(page: Page, id: string) {
  await clickNode(page, id, 'right');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The node's marks under it, as drawn: `contract`, `undeveloped`, both or neither. */
async function marks(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return (node?.decorators ?? [])
    .map((decorator) => decorator.type)
    .filter((type) => type === 'contract' || type === 'undeveloped')
    .sort();
}

test('a goal to be supported by contract is drawn with the decorator and said so in Element Properties', async ({ page }) => {
  await opened(page, SAMPLE);
  expect(await marks(page, 'G2')).toEqual(['contract']);
  expect(await marks(page, 'G3')).toEqual(['undeveloped']);
  // With the uninstantiated mark too: the combined mark (Table 1:4-1).
  const g4 = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'G4')!;
  expect(g4.decorators.map((decorator) => decorator.type).sort()).toEqual(['contract', 'uninstantiated']);
  await clickNode(page, 'G2');
  await expect(page.getByTestId('element-properties')).toContainText('Goal, to be supported by contract');
  // One Support choice, By contract chosen, and no standing sentence (UT1, UT7): choosing the other
  // mark says what it replaced when it is done (e2e/support.spec.ts).
  const support = page.getByTestId('element-support');
  await expect(support.getByRole('radio', { name: 'By contract' })).toBeChecked();
  await expect(support.getByRole('radio', { name: 'Undeveloped' })).toBeEnabled();
  await expect(support).toHaveText('Support\u2060SupportNoneUndevelopedBy contract');
});

test('the mark is set from a goal’s menu in place of the undeveloped mark, cleared again, and taken back by one undo', async ({ page }) => {
  await opened(page, SAMPLE);
  await (await menuOf(page, 'G3')).getByRole('menuitem', { name: 'Mark as to be supported by contract' }).click();
  await expect(status(page)).toHaveText('G3 marked as to be supported by contract, in place of its undeveloped mark.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  // Back to undeveloped from the undeveloped item: the marks exclude each other.
  await (await menuOf(page, 'G3')).getByRole('menuitem', { name: 'Mark as undeveloped' }).click();
  await expect(status(page)).toHaveText('G3 marked as undeveloped, in place of its to-be-supported-by-contract mark.');
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
  // Cleared from the same item, now its other words.
  await (await menuOf(page, 'G2')).getByRole('menuitem', { name: 'Clear the to-be-supported-by-contract mark' }).click();
  await expect(status(page)).toHaveText('To-be-supported-by-contract mark of G2 cleared.');
  await expect.poll(() => marks(page, 'G2')).toEqual([]);
  // One undo step each.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
  await expect.poll(() => revision(page)).toBe(7);
  await expect(status(page)).not.toHaveText(/AF-/);
});

test('a supported goal is not offered the mark, and the menu is in Japanese too', async ({ page }) => {
  await opened(page, SAMPLE);
  // G1 is supported (GSN v3 1:4.3.2): the core refuses it (AF-EDIT-077), and the menu does not offer it.
  const menu = await menuOf(page, 'G1');
  // The public item comes with the element's details, as the mark's would.
  await expect(menu.getByRole('menuitem', { name: 'Make public' })).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: /supported by contract/ })).toHaveCount(0);
  await page.keyboard.press('Escape');

  await opened(page, SAMPLE, 'ja');
  await (await menuOf(page, 'G2')).getByRole('menuitem', { name: '契約による支持予定の印を外す' }).click();
  await expect(status(page)).toHaveText('G2 の契約による支持予定の印を外しました。');
  await expect.poll(() => marks(page, 'G2')).toEqual([]);
});

test('a marked goal supported in its module is an error under GSN3-MOD-013, with no repair', async ({ page }) => {
  await opened(page, CHECKS);
  await page.getByTestId('problem-counts').click();
  const supported = problems(page).filter({ hasText: 'AF-GSN-020' });
  await expect(supported).toHaveCount(1);
  await expect(supported).toContainText('Goal G1 is marked to be supported by contract, yet it is supported in its own module');
  await expect(supported).toContainText('AF-GSN-020 · GSN3-MOD-013');
  await supported.click();
  await expect(page.getByTestId('problem-repair')).toHaveCount(0);
  // A tag that marks nothing is kept, not drawn, and said (AF-VIEW-023).
  await expect(problems(page).filter({ hasText: 'AF-VIEW-023' })).toHaveCount(3);
  // Clearing the mark is never refused, and ends the problem.
  await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Clear the to-be-supported-by-contract mark' }).click();
  await expect(problems(page).filter({ hasText: 'AF-GSN-020' })).toHaveCount(0);
});
