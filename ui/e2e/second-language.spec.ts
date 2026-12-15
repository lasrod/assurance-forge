// A case's second language chosen (#1322, decided 15 December 2026, option
// B): Edit ▸ Second language… and Element Properties' Add a language… open
// one dialog. Chosen, the case has a field in that language beside the
// English one, which takes the focus, and a popup there says so with Undo.
// Nothing is stored in the file until a text is written in the language;
// None (English only) or Undo takes a choice with nothing written back. A
// file that holds another second language refuses the choice, with that
// language and how many texts hold it. The choice wins over the interface
// language for the session.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { consequence } from './patterns';
import { wait } from './waits';

const SEVERAL = 'languages.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const revision = async (page: Page) => (await hook(page))?.revision;
const dialog = (page: Page) => page.getByRole('dialog');
const languageField = (page: Page) => dialog(page).getByTestId('second-language-choice').getByRole('button');
const listbox = (page: Page) => page.getByRole('listbox');
const confirm = (page: Page) => page.getByTestId('second-language-confirm');
const addLanguage = (page: Page) => page.getByTestId('element-add-language');
const second = (page: Page) => page.getByTestId('element-statement-second');

/** A new case, in the interface's language, with its one Goal selected. */
async function newCase(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?theme=light&lang=${language}`);
  await page.getByTestId('welcome').getByRole('button').nth(1).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length ?? 0, { timeout: wait(15_000) }).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await select(page, (await hook(page)).diagram!.diagram.nodes[0]!.id, 'G1');
}

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Selects a node by a click on its centre, as drawn. */
async function select(page: Page, id: string, identifier = id) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue(identifier);
}

async function choose(page: Page, name: RegExp | string) {
  await languageField(page).click();
  await listbox(page).getByRole('option', { name }).click();
  await expect(listbox(page)).toBeHidden();
}

async function editMenu(page: Page, edit = 'Edit', item = 'Second language…') {
  await page.getByRole('menuitem', { name: edit, exact: true }).click();
  await page.getByRole('menu', { name: edit }).getByRole('menuitem', { name: item }).click();
}

test('German chosen on a new case: its field takes the focus, a German description is written, and only that text holds lang="de"', async ({ page }) => {
  await newCase(page);
  await expect(second(page)).toHaveCount(0);
  await addLanguage(page).click();
  await expect(dialog(page)).toHaveAccessibleName('Second language');
  // English first, read only; the second opens on English alone, and starts with the focus.
  await expect(page.getByTestId('second-language-first')).toContainText('English');
  await expect(languageField(page)).toBeFocused();
  await expect(languageField(page)).toContainText('None (English only)');
  await expect(confirm(page)).toHaveText('Use English only');
  // English alone is what the case is: choosing it would change nothing.
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  await choose(page, /^German/);
  await expect(confirm(page)).not.toHaveAttribute('aria-disabled', 'true');
  await expect(confirm(page)).toHaveText('Use German');
  const before = await revision(page);
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  // The German field is there and has the focus; Add a language… is gone.
  await expect(second(page)).toBeFocused();
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await expect(addLanguage(page)).toHaveCount(0);
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName(/Description.*English/);
  await expect(second(page)).toHaveAccessibleName(/Description.*German/);
  await expect(consequence(page)).toContainText('Texts can now be written in German. The file keeps it once one is.');
  // Nothing changed in the file.
  expect(await revision(page)).toBe(before);
  await second(page).fill('Das System ist sicher.');
  await second(page).press('Tab');
  await expect.poll(() => revision(page)).toBe((before ?? 0) + 1);
  // Saved, the file holds lang="de" for that text alone.
  const [download] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Control+s')]);
  const text = readFileSync((await download.path())!, 'utf8');
  expect(text.match(/lang="de"/g)).toHaveLength(1);
  expect(text).toMatch(/<value[^>]*lang="de"[^>]*content="Das System ist sicher\."|<value[^>]*content="Das System ist sicher\."[^>]*lang="de"/);
});

test('a choice with nothing written is taken back by Undo, and by None (English only), from Edit ▸ Second language…', async ({ page }) => {
  await newCase(page);
  await editMenu(page);
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(second(page)).toBeFocused();
  await expect(second(page)).toHaveAttribute('lang', 'fr');
  // Undo in the popup: one field again, and Add a language… back.
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect(second(page)).toHaveCount(0);
  // The field the focus was on has gone: it goes to Add a language….
  await expect(addLanguage(page)).toBeFocused();
  // Chosen again, then None (English only) from the menu.
  await addLanguage(page).click();
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(second(page)).toHaveAttribute('lang', 'fr');
  await editMenu(page);
  await expect(languageField(page)).toContainText('French');
  await choose(page, 'None (English only)');
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(second(page)).toHaveCount(0);
  expect(await revision(page)).toBe(1);
});

test('a file that holds German refuses French, saying how many texts hold German; German is the one it has', async ({ page }) => {
  await opened(page, SEVERAL);
  await select(page, 'G1');
  await expect(addLanguage(page)).toHaveCount(0);
  await editMenu(page);
  await expect(languageField(page)).toContainText('German');
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(dialog(page)).toContainText('6 texts are written in German, the one second language besides English. Choose it, or None.');
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  // None is refused alike; German is not.
  await choose(page, 'None (English only)');
  await expect(dialog(page)).not.toContainText('6 texts are written in German,');
  await confirm(page).click();
  await expect(dialog(page)).toContainText('6 texts are written in German,');
  // German is the file's already: choosing it would change nothing.
  await choose(page, /^German/);
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();
  await expect(second(page)).toHaveAttribute('lang', 'de');
  expect(await revision(page)).toBe(1);
});

test('in the Japanese interface German chosen wins over Japanese, and stays when the interface changes', async ({ page }) => {
  await newCase(page, 'ja');
  // Japanese is the interface's: a field for it, and no Add a language….
  await expect(second(page)).toHaveAttribute('lang', 'ja');
  await expect(addLanguage(page)).toHaveCount(0);
  await editMenu(page, '編集', '第 2 言語…');
  await expect(dialog(page)).toHaveAccessibleName('第 2 言語');
  await expect(languageField(page)).toContainText('日本語');
  await choose(page, /^ドイツ語/);
  await expect(confirm(page)).toHaveText('ドイツ語を使う');
  await confirm(page).click();
  await expect(second(page)).toBeFocused();
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await expect(consequence(page)).toContainText('ドイツ語でテキストを書けるようになりました。');
  // The interface in English, then Japanese again: German stays.
  await page.keyboard.press('Escape');
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName(/Description/);
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName(/説明/);
  await expect(second(page)).toHaveAttribute('lang', 'de');
});
