// Edit ▸ Set language of untagged texts… (#1195, W92; "mark unknown, tag
// later", decided on 13 December 2026). A case whose texts carry no
// language is shown as of no known language; the person says which
// language they are in, sees how many texts that tags and how many it must
// leave, and tags them in one undo step. Nothing is chosen at first (LG8),
// and a text already tagged is never changed (LG1).

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'untagged.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;
const dialog = (page: Page) => page.getByRole('dialog');
const languageField = (page: Page) => dialog(page).getByTestId('untagged-language').getByRole('button');
const listbox = (page: Page) => page.getByRole('listbox');
const confirm = (page: Page) => page.getByTestId('untagged-confirm');

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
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

/** The Edit menu's item, opened from the menu bar. */
async function editItem(page: Page, edit: string, item: string) {
  await page.getByRole('menuitem', { name: edit, exact: true }).click();
  return page.getByRole('menu', { name: edit }).getByRole('menuitem', { name: item });
}

/** How many times the texts with no language were counted, by any language or none. */
const counts = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'untaggedTexts').length);

async function choose(page: Page, name: RegExp | string) {
  await languageField(page).click();
  await listbox(page).getByRole('option', { name }).click();
  await expect(listbox(page)).toBeHidden();
}

test('the texts with no language are tagged with the language chosen, in one undo step', async ({ page }) => {
  await opened(page);
  // Before: G1's statement is a value in no language, read only beside an empty English field.
  await select(page, 'G1');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  const item = await editItem(page, 'Edit', 'Set language of untagged texts…');
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  await item.click();
  await expect(dialog(page)).toHaveAccessibleName('Language of untagged texts');
  // The language is asked first, and nothing is chosen (LG8): nothing can be tagged yet.
  await expect(languageField(page)).toBeFocused();
  await expect(languageField(page)).toContainText('Choose a language');
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  await expect(confirm(page)).toHaveAccessibleDescription('Choose a language');
  // How many texts have no language is there from the start; what it tags, once chosen.
  await expect(page.getByTestId('untagged-without')).toContainText('11');
  await expect(page.getByTestId('untagged-to-tag')).not.toContainText(/\d/);
  // English: G2's German is left, as G2 holds English already.
  await choose(page, /^English/);
  await expect(page.getByTestId('untagged-to-tag')).toContainText('10');
  await expect(page.getByTestId('untagged-left')).toContainText('1');
  await expect(confirm(page)).toHaveText('Tag 10 texts');
  await expect(page.getByTestId('untagged-said')).toHaveText('10 texts to tag as English; 1 left without a language.');
  // Another language, typed as a tag: the field comes with the focus.
  await choose(page, 'Other language');
  const tag = dialog(page).getByTestId('untagged-tag');
  await expect(tag).toBeFocused();
  // A tag on its way ("de-" of "de-DE") is not called wrong while it is typed; once left, it is.
  const error = 'Enter a language tag, such as en, de or ja-JP.';
  await tag.pressSequentially('de-');
  await expect(page.getByTestId('untagged-said')).toHaveText('');
  await expect(dialog(page)).not.toContainText(error);
  await page.keyboard.press('Tab');
  await expect(dialog(page)).toContainText(error);
  await expect(page.getByTestId('untagged-said')).toHaveText(error);
  await expect(confirm(page)).toHaveAccessibleDescription('Enter a language tag');
  // A character no tag has is said at once.
  await tag.fill('de_DE');
  await expect(dialog(page)).toContainText(error);
  // Enter leaves the focus on the field its error is at; with nothing typed, it goes to the action, which says so.
  await tag.press('Enter');
  await expect(tag).toBeFocused();
  await tag.fill('');
  await expect(dialog(page)).not.toContainText(error);
  await tag.press('Enter');
  await expect(confirm(page)).toBeFocused();
  await expect(confirm(page)).toHaveAccessibleDescription('Enter a language tag');
  await tag.fill('de');
  await expect(dialog(page)).not.toContainText(error);
  await expect(page.getByTestId('untagged-to-tag')).toContainText('11');
  await expect(page.getByTestId('untagged-left')).toContainText('0');
  await expect(tag.locator('xpath=ancestor::*[contains(@class,"datum-field")][1]')).toContainText('German');
  await expect(page.getByTestId('untagged-said')).toHaveText('11 texts to tag as German; 0 left without a language.');
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Tagged 11 texts as German.');
  // After: German is the case's second language (LG4), its statement in German's field.
  await select(page, 'G1');
  const german = page.getByTestId('element-statement-second');
  await expect(german).toHaveValue('Das Bremssystem hält das Fahrzeug innerhalb des angegebenen Weges an.');
  await expect(german).toHaveAttribute('lang', 'de');
  // G2's English is as it was (LG1).
  await select(page, 'G2');
  await expect(page.getByTestId('element-statement')).toHaveValue('Braking is safe on a wet road.');
  // Nothing is left to tag: the item says so.
  const done = await editItem(page, 'Edit', 'Set language of untagged texts…');
  await expect(done).toHaveAttribute('aria-disabled', 'true');
  await expect(done).toContainText('Every text has a language');
  await page.keyboard.press('Escape');
  // One undo step takes every tag back.
  await (await editItem(page, 'Edit', 'Undo')).click();
  await expect.poll(() => revision(page)).toBe(3);
  await select(page, 'G1');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  await expect(page.getByTestId('element-statement-second')).toHaveCount(0);
});

test('in the Japanese interface the languages are named in Japanese, Japanese the second offered', async ({ page }) => {
  await opened(page, 'ja');
  await (await editItem(page, '編集', '言語のないテキストに言語を設定…')).click();
  await expect(dialog(page)).toHaveAccessibleName('言語のないテキストの言語');
  await languageField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^英語\s*EN$/, /^日本語\s*JA$/, 'その他の言語']);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(1);
});

test('the texts with no language are counted when the menu bar is used, not after every edit', async ({ page }) => {
  await opened(page);
  // Opened and drawn: nothing counted, as no one has asked.
  await expect(page.getByTestId('status')).not.toBeEmpty();
  expect(await counts(page)).toBe(0);
  const item = await editItem(page, 'Edit', 'Set language of untagged texts…');
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  expect(await counts(page)).toBe(1);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  // An edit: the count is not made again for it.
  await select(page, 'G1');
  await page.getByTestId('element-statement').fill('Braking is safe.');
  await page.getByTestId('element-statement').press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('status')).not.toBeEmpty();
  expect(await counts(page)).toBe(1);
  // The menu used again: counted again, for the case as it is now.
  const again = await editItem(page, 'Edit', 'Set language of untagged texts…');
  await expect(again).not.toHaveAttribute('aria-disabled', 'true');
  expect(await counts(page)).toBe(2);
});

test('the Edit menu opened straight from a text being written counts the case as that leaves it', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  await page.getByTestId('element-statement').fill('Braking is safe.');
  // The press takes the focus from the field, which makes the edit with the menu open; the pointer then rests.
  const item = await editItem(page, 'Edit', 'Set language of untagged texts…');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
});

test('a location of no language, read only, is in the monospace face as the Location field above it, its label on its first line (#1272)', async ({ page }) => {
  await opened(page);
  await select(page, 'Sn1');
  const field = page.getByTestId('element-location');
  const row = page.getByTestId('element-location-other');
  await expect(row).toContainText('berichte/bremsen-nass.pdf');
  const face = (element: HTMLElement) => getComputedStyle(element).fontFamily;
  const fieldFace = await field.evaluate(face);
  expect(fieldFace).toContain('Mono');
  expect(await row.locator('.datum-field-value').evaluate(face)).toBe(fieldFace);
  // The value wraps in the narrow dock: its label is on its first line, not between its lines.
  const lines = await row.locator('.datum-field-value').evaluate((element) => element.getBoundingClientRect().height / parseFloat(getComputedStyle(element).lineHeight));
  expect(lines, 'the value wraps').toBeGreaterThanOrEqual(2);
  const firstLine = (element: HTMLElement) => {
    const range = document.createRange();
    range.setStart(document.createTreeWalker(element, NodeFilter.SHOW_TEXT).nextNode()!, 0);
    range.setEnd(range.startContainer, 1);
    return range.getBoundingClientRect().bottom;
  };
  const label = await row.locator('.datum-field-label').evaluate(firstLine);
  const value = await row.locator('.datum-field-value').evaluate(firstLine);
  expect(Math.abs(label - value), `label ${label}, value ${value}`).toBeLessThanOrEqual(1);
});
