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
  await expect(confirm(page)).toBeDisabled();
  await expect(page.getByTestId('untagged-counts')).toBeEmpty();
  // English: G2's German is left, as G2 holds English already.
  await choose(page, /^English/);
  await expect(page.getByTestId('untagged-to-tag')).toContainText('10');
  await expect(page.getByTestId('untagged-left')).toContainText('1');
  await expect(confirm(page)).toHaveText('Tag 10 texts');
  // Another language, typed as a tag: one that is no tag is said on its field.
  await choose(page, 'Other language…');
  // The tag's field comes next, after the language's.
  const tag = dialog(page).getByTestId('untagged-tag');
  await expect(languageField(page)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(tag).toBeFocused();
  await tag.fill('de_DE');
  await expect(dialog(page)).toContainText('This is not a language tag, such as en, de or ja-JP. Nothing was tagged.');
  await expect(confirm(page)).toBeDisabled();
  await tag.fill('de');
  await expect(page.getByTestId('untagged-counts')).toContainText('German · de');
  await expect(page.getByTestId('untagged-to-tag')).toContainText('11');
  await expect(page.getByTestId('untagged-left')).toContainText('0');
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
  await expect(listbox(page).getByRole('option')).toHaveText([/^英語\s*en$/, /^日本語\s*ja$/, 'その他の言語…']);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(1);
});
