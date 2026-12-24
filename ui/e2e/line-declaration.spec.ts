// A line's declaration (#940, W89 of the mapping record): a removal refused
// for what a line is declared names that line and its declaration; the
// line's Element Properties show the declaration and its description, and
// Clear declaration, after a confirmation, sets it back to asserted in one
// undo step, after which the removal is made. Nothing is drawn for it.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';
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

/** Selects the line of `relationship` that ends at `to` by a click on its first segment. */
async function selectLine(page: Page, relationship: string, to: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const view = state.viewport!;
  const [a, b] = edge.points;
  await page.mouse.click(box.x + ((a!.x + b!.x) / 2) * view.scale + view.offsetX, box.y + ((a!.y + b!.y) / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(`${relationship} ${edge.from} ${to}`);
}

const REFUSED =
  'Nothing changed. G4’s line to G5 and G6 is declared assumed: removing G6 would change what is assumed. Select the line to see its declaration and clear it in Element Properties.';

test('a refused removal names the declared line, whose properties clear the declaration', async ({ page, browserName }) => {
  const shot = (name: string) => (browserName === 'chromium' ? page.screenshot({ path: `test-results/940/${name}.png` }) : Promise.resolve());
  await opened(page);
  // The removal of G6 is refused, naming the line and its declaration.
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toHaveText(REFUSED);
  expect(await revision(page)).toBe(1);
  await shot('3-refusal-names-the-line');

  // The line's properties show the declaration in words, in its SACM
  // relationship section, which opens for a declared line.
  await selectLine(page, 'I2', 'G6');
  const declaration = page.getByTestId('line-declaration');
  await expect(declaration).toContainText('Assumed');
  // Nothing new is drawn: the diagram is what it was.
  expect((await hook(page)).diagram!.diagram.edges.filter((edge) => edge.relationship === 'I2')).toHaveLength(2);
  await shot('1-line-selected-declaration-shown');

  // Clear declaration asks first, saying what it does.
  await page.getByTestId('line-declaration-clear').click();
  await expect(consequence(page)).toContainText('G4’s line to G5 and G6 will be asserted, no longer declared Assumed');
  await shot('2-clear-declaration-popup');
  await consequence(page).getByRole('button', { name: 'Clear declaration' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('G4’s line to G5 and G6 is asserted again: its declaration, Assumed, is cleared.');
  // The section stays open, showing what the declaration now is.
  await expect(declaration).toBeVisible();
  await expect(declaration).toContainText('Asserted');
  await expect(page.getByTestId('line-declaration-clear')).toHaveCount(0);

  // The removal is made now.
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => drawn(page, 'G6')).toBe(false);
  await shot('4-removal-after-clear');

  // Undo takes the removal back, then the clear: one step each.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => drawn(page, 'G6')).toBe(true);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(5);
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toHaveText(REFUSED);
});

test('a refused move names the declared line, in Japanese too', async ({ page }) => {
  await opened(page, 'ja');
  await (await menuOf(page, 'G6')).getByRole('menuitem', { name: '移動…' }).click();
  await expect(page.locator('.af-move-banner')).toBeVisible();
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'G1')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(status(page)).toContainText('G4 から G5、G6 への線は「仮定」と宣言されています。G6 を移動すると、仮定されている内容が変わります。');
  expect(await revision(page)).toBe(1);
});

test('a described line shows its description, and an asserted one offers no clear', async ({ page }) => {
  await opened(page);
  await selectLine(page, 'I1', 'G3');
  await page.getByRole('button', { name: 'SACM relationship', exact: true }).click();
  await expect(page.getByTestId('line-description')).toHaveValue('Hardware and software faults together are all the faults.');
  await expect(page.getByTestId('line-declaration')).toContainText('Asserted');
  await expect(page.getByTestId('line-declaration-clear')).toHaveCount(0);
});

test('a line’s description is written in both languages, each in one edit that Undo takes back (W109, #1603)', async ({ page }) => {
  await opened(page);
  await selectLine(page, 'I1', 'G3');
  await page.getByRole('button', { name: 'SACM relationship', exact: true }).click();
  const english = page.getByTestId('line-description');
  await english.fill('Every fault is one of the two.');
  await english.press('Control+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Description changed');
  // The line stays selected, its section open and the field focused.
  await expect(english).toHaveValue('Every fault is one of the two.');
  await expect(english).toBeFocused();

  await showLanguage(page, 'JA');
  const japanese = page.getByTestId('line-description-second');
  await expect(japanese).toHaveValue('ハードウェア故障とソフトウェア故障ですべての故障となる。');
  await japanese.fill('故障は二つのどちらかである。');
  await japanese.press('Control+Enter');
  await expect.poll(() => revision(page)).toBe(3);

  // Out of the field, Undo takes the last one back.
  await japanese.blur();
  await page.keyboard.press('Control+z');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(japanese).toHaveValue('ハードウェア故障とソフトウェア故障ですべての故障となる。');
  await showLanguage(page, 'EN');
  await expect(english).toHaveValue('Every fault is one of the two.');
});

test('a line with no description offers the empty field', async ({ page }) => {
  await opened(page);
  await selectLine(page, 'I2', 'G6');
  await expect(page.getByTestId('line-description')).toHaveValue('');
});
