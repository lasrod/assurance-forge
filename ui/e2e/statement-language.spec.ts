// A statement's text said to be in another language, or removed, from its
// menu in Element Properties (#1307, option A, decided on 15 December 2026).
// The English field moves its text to the second language where that holds
// none, else swaps the two or moves replacing the other, which a popup says
// with Undo; a row read only is made the English or the second text; each
// removes its own. Each is one edit and one undo step. Clearing a field
// removes its value: the saved file holds no empty one. The menu is DATUM's
// field menu, a "⋯" at the end of the label row (lasrod/datum-ui#250, #1393).

import { readFileSync } from 'node:fs';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';
import { consequence } from './patterns';

const SEVERAL = 'languages.sacm.xmi';
const UNTAGGED = 'untagged.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;
const english = (page: Page) => page.getByTestId('element-statement');
const german = (page: Page) => page.getByTestId('element-statement-second');
/** The text in the language not shown, read only, where there is none in the one shown. */
const held = (page: Page) => page.getByTestId('element-statement-held');
const others = (page: Page) => page.getByTestId('element-statement-other');
/** The language menu's trigger on the field `testId`, at its label row's end. */
const fieldMenu = (page: Page, testId: string) => page.locator('.af-text-property', { has: page.getByTestId(testId) }).locator('.datum-field-label-action');
/** The language menus of the rows read only. */
const rowMenus = (page: Page) => others(page).locator('.datum-field-label-action');

async function opened(page: Page, language: 'en' | 'ja' = 'en', sample = SEVERAL) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Selects a node by a click on its centre, as drawn. */
async function select(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

/** Chooses `item` from the language menu `menu`, by the pointer. */
async function choose(page: Page, menu: Locator, item: string) {
  await menu.click();
  await page.getByRole('menuitem', { name: item, exact: true }).click();
}

/** What File ▸ Save downloads. */
async function saved(page: Page) {
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    (async () => {
      await page.getByRole('menuitem', { name: 'File', exact: true }).click();
      await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Save', exact: true }).click();
    })(),
  ]);
  return readFileSync((await download.path())!, 'utf8');
}

/** The values of the description `id` in a saved file, as `lang:content`: read as XML, so that none is missed for how it is written (#1784). */
function values(page: Page, file: string, id: string): Promise<string[]> {
  return page.evaluate(
    ([file, id]) => {
      const read = new DOMParser().parseFromString(file, 'application/xml');
      if (read.querySelector('parsererror')) throw new Error('The saved file is not XML.');
      const described = [...read.querySelectorAll('description')].filter((each) => each.getAttribute('xmi:id') === id);
      if (described.length !== 1) throw new Error(`The saved file has ${described.length} descriptions ${id}.`);
      return [...described[0]!.querySelectorAll('value')].map((each) => `${each.getAttribute('lang') ?? ''}:${each.getAttribute('content') ?? ''}`);
    },
    [file, id] as const,
  );
}

test('the English text moved to German, where it holds none: one edit, one undo step, and the diagram then shows German', async ({ page }) => {
  await opened(page);
  await select(page, 'S1');
  // A field with no text has no menu; the text under it has.
  await showLanguage(page, 'DE');
  await expect(fieldMenu(page, 'element-statement-second')).toHaveCount(0);
  await expect(held(page).locator('.datum-field-label-action')).toHaveAccessibleName('Actions for Description, English');
  await showLanguage(page, 'EN');
  const menu = fieldMenu(page, 'element-statement');
  await expect(menu).toHaveAccessibleName('Actions for Description, English');
  await menu.click();
  const items = page.getByRole('menu').getByRole('menuitem');
  await expect(items).toHaveText(['Move to German', 'Remove the English text']);
  await items.first().click();
  await expect.poll(() => revision(page)).toBe(2);
  // The switch follows the text.
  await expect(english(page)).toHaveCount(0);
  await expect(german(page)).toHaveValue('Argument over each identified hazard.');
  // The status line says it, and that the diagram shows German now (LG5).
  await expect(status(page)).toContainText('Moved the English text to German. The diagram now shows the German text.');
  // The focus goes with the text.
  await expect(german(page)).toBeFocused();
  // Undo takes it back as one step.
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(held(page)).toContainText('Argument over each identified hazard.');
  await expect(german(page)).toHaveValue('');
});

for (const place of ['the case', 'a proposal'] as const) {
  test(`a text typed in the English field, then moved to German, in ${place}: one edit, not written back as English (#1778)`, async ({ page }) => {
    const text = 'Der Anhalteweg wird eingehalten.';
    await opened(page);
    await select(page, 'G1');
    if (place === 'a proposal') {
      await page.getByTestId('element-review-propose').click();
      await expect(page.getByTestId('proposal-banner')).toBeVisible();
      // History can show the banner before the preview is drawn (#1744).
      // Count the four edits from the preview, not from opening the case.
      await expect.poll(() => revision(page)).toBe(2);
    }
    const before = (await revision(page))!;
    // A new Goal, which holds no text yet.
    await select(page, 'G1');
    await page.keyboard.press('Shift+F10');
    await page.getByRole('menuitem', { name: 'Add Goal', exact: true }).click();
    await expect.poll(() => revision(page)).toBe(before + 1);
    await expect(english(page)).toHaveValue('');
    await english(page).fill(text);
    await english(page).press('Tab');
    await expect.poll(() => revision(page)).toBe(before + 2);
    await choose(page, fieldMenu(page, 'element-statement'), 'Move to German');
    await expect(german(page)).toHaveValue(text);
    await expect(german(page)).toBeFocused();
    await showLanguage(page, 'EN');
    await expect(held(page)).toContainText(text);
    await expect(english(page)).toHaveValue('');
    // One Undo takes back the move, and nothing was sent after it: the text is English again, and German alone holds none.
    await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
    await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
    await expect(english(page)).toHaveValue(text);
    await expect.poll(() => revision(page)).toBe(before + 4);
    await showLanguage(page, 'DE');
    await expect(german(page)).toHaveValue('');
  });
}

test('a text typed, then moved replacing the German text: one edit, not written back as English (#1778)', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  await english(page).fill('Typed in the English field.');
  await english(page).press('Control+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await choose(page, fieldMenu(page, 'element-statement'), 'Move to German, replacing its text');
  await expect(german(page)).toHaveValue('Typed in the English field.');
  await expect(german(page)).toBeFocused();
  // The saved file is of the edits so far: a text written back would be in it.
  const file = await saved(page);
  expect(await values(page, file, 'd_G1')).toEqual(['de:Typed in the English field.']);
  expect(await revision(page)).toBe(3);
});

test('swapped with the German text: both kept, each in the other’s language, and the menu keeps the focus', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  const menu = fieldMenu(page, 'element-statement');
  await menu.click();
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['Swap with the German text', 'Move to German, replacing its text', 'Remove the English text']);
  await page.getByRole('menuitem', { name: 'Swap with the German text' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english(page)).toHaveValue('Die Bremsanlage hält das Fahrzeug innerhalb der angegebenen Strecke an.');
  await expect(status(page)).toContainText('Swapped the English text and the German text.');
  await expect(consequence(page)).toHaveCount(0);
  await expect(menu).toBeFocused();
  await showLanguage(page, 'DE');
  await expect(german(page)).toHaveValue('The braking system stops the vehicle within the stated distance.');
  const file = await saved(page);
  // Each value keeps its place; only the tags change.
  expect(await values(page, file, 'd_G1')).toEqual(['de:The braking system stops the vehicle within the stated distance.', 'en:Die Bremsanlage hält das Fahrzeug innerhalb der angegebenen Strecke an.']);
});

test('moved replacing the German text: a popup says so under the fields, covering none, and its Undo restores both', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  await choose(page, fieldMenu(page, 'element-statement'), 'Move to German, replacing its text');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(german(page)).toHaveValue('The braking system stops the vehicle within the stated distance.');
  const popup = consequence(page);
  await expect(popup).toContainText('The German text was replaced. The diagram now shows the German text.');
  // Said once (#990): the status line, which says it too, is quiet for assistive technology.
  await expect(status(page)).toHaveAttribute('aria-hidden', 'true');
  // Under the description's fields: it covers neither.
  const below = (await german(page).boundingBox())!;
  const shown = (await popup.boundingBox())!;
  expect(shown.y).toBeGreaterThanOrEqual(below.y + below.height);
  await popup.getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  // Undone, the switch stays.
  await expect(german(page)).toHaveValue('Die Bremsanlage hält das Fahrzeug innerhalb der angegebenen Strecke an.');
  await showLanguage(page, 'EN');
  await expect(english(page)).toHaveValue('The braking system stops the vehicle within the stated distance.');
  await expect(consequence(page)).toHaveCount(0);
});

test('a French row made the English text, replacing it, and the text in no language removed; the others kept', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await expect(others(page)).toHaveCount(2);
  const rows = rowMenus(page);
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toHaveAccessibleName('Actions for Description, French');
  await expect(rows.nth(1)).toHaveAccessibleName('Actions for Description, no language');
  await rows.nth(0).click();
  // A row is made the field's text, never swapped with it.
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['Make this the English text', 'Make this the German text', 'Remove the French text']);
  await page.getByRole('menuitem', { name: 'Make this the English text' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english(page)).toHaveValue("La distance d'arrêt est respectée sur route sèche et plane.");
  await expect(consequence(page)).toContainText('The English text was replaced.');
  await expect(others(page)).toHaveCount(1);
  await expect(others(page)).toContainText('Stops within the stated distance.');
  await choose(page, rowMenus(page), 'Remove the text in no language');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(others(page)).toHaveCount(0);
  await expect(status(page)).toContainText('Removed the text in no language.');
  const file = await saved(page);
  expect(await values(page, file, 'd_G2')).toEqual(["en:La distance d'arrêt est respectée sur route sèche et plane.", 'de:Der Anhalteweg wird auf trockener, ebener Straße eingehalten.']);
});

test('removing the English text, or clearing a field, leaves no empty value in the saved file; a text with none left goes', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  await choose(page, fieldMenu(page, 'element-statement'), 'Remove the English text');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english(page)).toHaveValue('');
  await expect(status(page)).toContainText('Removed the English text. The diagram now shows the German text.');
  // The German field cleared: the description holds nothing, and goes.
  await expect(held(page)).toContainText('Die Bremsanlage');
  await select(page, 'G3');
  await showLanguage(page, 'DE');
  await german(page).fill('');
  await german(page).press('Tab');
  await expect.poll(() => revision(page)).toBe(3);
  const file = await saved(page);
  expect(file).not.toContain('content=""');
  expect(await values(page, file, 'd_G1')).toEqual(['de:Die Bremsanlage hält das Fahrzeug innerhalb der angegebenen Strecke an.']);
  expect(file).not.toContain('d_G3');
});

test('in the Japanese interface the menu and what it says are in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await select(page, 'G1');
  const menu = fieldMenu(page, 'element-statement');
  await expect(menu).toHaveAccessibleName('説明（英語）の操作');
  await menu.click();
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['ドイツ語のテキストと入れ替え', 'ドイツ語に移動して既存のテキストを置き換え', '英語のテキストを削除']);
  await page.getByRole('menuitem', { name: 'ドイツ語に移動して既存のテキストを置き換え' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(consequence(page)).toContainText('ドイツ語のテキストを置き換えました。');
  await expect(status(page)).toContainText('英語のテキストをドイツ語に移動し、既存のテキストを置き換えました。');
});

test('the menu is used by the keyboard: opened with Enter, an item chosen with the arrows, and the focus goes to the text', async ({ page }) => {
  await opened(page);
  await select(page, 'S1');
  const menu = fieldMenu(page, 'element-statement');
  await menu.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menuitem', { name: 'Move to German' })).toBeFocused();
  // Escape closes it, the focus back on its button.
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await expect(menu).toBeFocused();
  await page.keyboard.press('Enter');
  await page.keyboard.press('ArrowDown');
  await expect(page.getByRole('menuitem', { name: 'Remove the English text' })).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(german(page)).toHaveValue('Argument over each identified hazard.');
  await expect(german(page)).toBeFocused();
});

test('in a case in English alone, a row made the English text: one field is left, the popup says so with Undo, and the focus is on it', async ({ page }) => {
  await opened(page, 'en', UNTAGGED);
  await select(page, 'G2');
  const row = rowMenus(page);
  await expect(row).toHaveAccessibleName('Actions for Description, no language');
  await row.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['Make this the English text', 'Remove the text in no language']);
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english(page)).toHaveValue('Das Bremsen ist auf nasser Straße sicher.');
  await expect(others(page)).toHaveCount(0);
  await expect(consequence(page)).toContainText('The English text was replaced.');
  await expect(english(page)).toBeFocused();
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(english(page)).toHaveValue('Braking is safe on a wet road.');
  await expect(others(page)).toHaveCount(1);
});
