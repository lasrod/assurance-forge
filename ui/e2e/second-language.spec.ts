// A case's second language chosen (#1322, decided 15 December 2026, option
// B): File ▸ Add a second language…, which is Second language… once the case
// has one, opens a dialog. Chosen, the case has a field in that language beside the
// English one, which takes the focus, and a popup there says so with Undo.
// Nothing is stored in the file until a text is written in the language;
// None (English only) or Undo takes a choice with nothing written back. A
// file that holds another second language refuses the choice, with that
// language and how many texts hold it. The choice wins over the interface
// language for the session.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { languageRadio, showLanguage } from './language-switch';
import { consequence } from './patterns';
import { wait } from './waits';
import { wholeCase } from './wholeCase';

const SEVERAL = 'languages.sacm.xmi';
/** The File menu's item while the case has no second language. */
const ADD = 'Add a second language…';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const revision = async (page: Page) => (await hook(page))?.revision;
const dialog = (page: Page) => page.getByRole('dialog');
const languageField = (page: Page) => dialog(page).getByTestId('second-language-choice').getByRole('button');
const listbox = (page: Page) => page.getByRole('listbox');
const confirm = (page: Page) => page.getByTestId('second-language-confirm');
const second = (page: Page) => page.getByTestId('element-statement-second');

/** A new case, in the interface's language, with its one Goal selected. */
async function newCase(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?theme=light&lang=${language}`);
  await page.getByTestId('welcome').getByRole('button', { name: language === 'ja' ? '新しいケース' : 'New case' }).click();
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

/** File ▸ `item`: Add a second language… while the case has none, Second language… after. */
async function fileMenu(page: Page, item = 'Second language…', menu = 'File') {
  await page.getByRole('menuitem', { name: menu, exact: true }).click();
  await page.getByRole('menu', { name: menu }).getByRole('menuitem', { name: item, exact: true }).click();
}

test('German chosen on a new case: its field takes the focus, a German description is written, and only that text holds lang="de"', async ({ page }) => {
  await newCase(page);
  await expect(second(page)).toHaveCount(0);
  await fileMenu(page, ADD);
  await expect(dialog(page)).toHaveAccessibleName('Add a second language');
  // English first, read only; the second opens with nothing chosen, and starts with the focus.
  await expect(page.getByTestId('second-language-first')).toContainText('English');
  await expect(languageField(page)).toBeFocused();
  await expect(languageField(page)).toContainText('Choose a language');
  await expect(confirm(page)).toHaveText('Use language');
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  // English alone is what the case is: it is not offered.
  await languageField(page).click();
  await expect(listbox(page).getByRole('option', { name: 'None (English only)' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(listbox(page)).toBeHidden();
  await choose(page, /^German/);
  await expect(confirm(page)).not.toHaveAttribute('aria-disabled', 'true');
  await expect(confirm(page)).toHaveText('Use German');
  const before = await revision(page);
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  // The German field is there and has the focus.
  await expect(second(page)).toBeFocused();
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await expect(languageRadio(page, 'DE')).toBeChecked();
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

test('a choice with nothing written is taken back by Undo, and by None (English only), from File ▸ Second language…', async ({ page }) => {
  await newCase(page);
  await fileMenu(page, ADD);
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(second(page)).toBeFocused();
  await expect(second(page)).toHaveAttribute('lang', 'fr');
  // Undo in the popup: one field again.
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect(second(page)).toHaveCount(0);
  // The field the focus was on has gone: it goes to the first language's.
  await expect(page.getByTestId('element-statement')).toBeFocused();
  // Chosen again, then None (English only) from the menu.
  await fileMenu(page, ADD);
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(second(page)).toHaveAttribute('lang', 'fr');
  await fileMenu(page);
  await expect(dialog(page)).toHaveAccessibleName('Second language');
  await expect(languageField(page)).toContainText('French');
  await choose(page, 'None (English only)');
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(second(page)).toHaveCount(0);
  expect(await revision(page)).toBe(1);
});

test('with no field on the page to say it at, the status bar says the language chosen, and English alone', async ({ page }) => {
  await opened(page, 'languages-en.sacm.xmi');
  // Nothing is selected: Element Properties shows no field.
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await fileMenu(page, ADD);
  await choose(page, /^German/);
  await confirm(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(page.getByTestId('status')).toHaveText('Texts can now be written in German. The file keeps it once one is.');
  await expect(consequence(page)).toBeHidden();
  // An element selected then has the German field.
  await select(page, 'G1');
  await expect(second(page)).toHaveAttribute('lang', 'de');
  // Its panel off, None (English only) is said there too.
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Element Properties' }).click();
  await page.keyboard.press('Escape');
  await fileMenu(page);
  await choose(page, 'None (English only)');
  await confirm(page).click();
  await expect(page.getByTestId('status')).toHaveText('Texts are now written in English only.');
});

test('a choice changed at a field, or taken back there, is what the status bar shows', async ({ page }) => {
  const status = page.getByTestId('status');
  await opened(page, 'languages-en.sacm.xmi');
  await fileMenu(page, ADD);
  await choose(page, /^German/);
  await confirm(page).click();
  await expect(status).toContainText('written in German');
  await select(page, 'G1');
  await fileMenu(page);
  await choose(page, /^French/);
  await confirm(page).click();
  // Said by the popup alone: the status bar shows it, silent.
  await expect(consequence(page)).toContainText('written in French');
  await expect(status).toContainText('written in French');
  await expect(status).toHaveAttribute('aria-hidden', 'true');
  // Undo goes back to the choice before, in its field, and the status bar says so.
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await expect(second(page)).toBeFocused();
  await expect(status).toContainText('written in German');
  await expect(status).not.toHaveAttribute('aria-hidden', 'true');
  // English alone takes the field with it: the status bar says it.
  await fileMenu(page);
  await choose(page, 'None (English only)');
  await confirm(page).click();
  await expect(second(page)).toHaveCount(0);
  await expect(status).toHaveText('Texts are now written in English only.');
});

test('a choice keeps the last edit and its Undo in the status bar', async ({ page }) => {
  await opened(page, 'languages-en.sacm.xmi');
  await select(page, 'G1');
  await page.getByTestId('element-statement').fill('The vehicle stops.');
  await page.getByTestId('element-statement').press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('status-undo')).toBeVisible();
  await fileMenu(page, ADD);
  await choose(page, /^German/);
  await confirm(page).click();
  await expect(consequence(page)).toContainText('written in German');
  await expect(page.getByTestId('status')).toContainText('written in German');
  await page.getByTestId('status-undo').click();
  await expect.poll(() => revision(page)).toBe(3);
  await showLanguage(page, 'EN');
  await expect(page.getByTestId('element-statement')).toHaveValue('The braking system stops the vehicle within the stated distance.');
});

test('a choice whose field is in a closed section is said by the status bar', async ({ page }) => {
  await newCase(page);
  const section = page.getByTestId('element-properties').getByRole('button', { expanded: true }).first();
  await section.click();
  await expect(page.getByTestId('element-properties').getByRole('button', { expanded: false }).first()).toBeVisible();
  await fileMenu(page, ADD);
  await choose(page, /^German/);
  await confirm(page).click();
  await expect(page.getByTestId('status')).toContainText('written in German');
  await expect(page.getByTestId('status')).not.toHaveAttribute('aria-hidden', 'true');
  await expect(consequence(page)).toBeHidden();
});

test('a choice made with an away element selected, whose texts are read only, is said by the status bar', async ({ page }) => {
  // The sample in English alone, so the case has no second language.
  await page.route('**/samples/modular.sacm.xmi', async (route) => {
    const answer = await route.fetch();
    await route.fulfill({ response: answer, body: (await answer.text()).replaceAll('lang="ja"', 'lang="en"') });
  });
  await opened(page, 'modular.sacm.xmi');
  await wholeCase(page, { ifModules: true });
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === 'away_goal_cited')!.shape.rect;
  const view = state.viewport!;
  await page.mouse.click(box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX, box.y + (rect.y + rect.height / 4) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe('away_goal_cited');
  await expect(page.getByTestId('element-statement')).toBeVisible();
  await fileMenu(page, ADD);
  await choose(page, /^German/);
  await confirm(page).click();
  await expect(page.getByTestId('status')).toContainText('written in German');
  await expect(page.getByTestId('status')).not.toHaveAttribute('aria-hidden', 'true');
  await expect(consequence(page)).toBeHidden();
});

test('a file that holds German refuses French, saying how many texts hold German; German is the one it has', async ({ page }) => {
  await opened(page, SEVERAL);
  await select(page, 'G1');
  await fileMenu(page);
  await expect(languageField(page)).toContainText('German');
  await choose(page, /^French/);
  await confirm(page).click();
  await expect(dialog(page)).toContainText('6 texts are written in German. Choose German.');
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  // None is refused alike; German is not.
  await choose(page, 'None (English only)');
  await expect(dialog(page)).not.toContainText('6 texts are written in German.');
  await confirm(page).click();
  await expect(dialog(page)).toContainText('6 texts are written in German.');
  // German is the file's already: choosing it would change nothing.
  await choose(page, /^German/);
  await expect(confirm(page)).toHaveAttribute('aria-disabled', 'true');
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();
  await showLanguage(page, 'DE');
  await expect(second(page)).toHaveAttribute('lang', 'de');
  expect(await revision(page)).toBe(1);
});

test('in the Japanese interface German chosen wins over Japanese, and stays when the interface changes', async ({ page }) => {
  await newCase(page, 'ja');
  // Japanese is the interface's, and a new case is written in it: its field, and the menu's item is not Add.
  await expect(second(page)).toHaveAttribute('lang', 'ja');
  await fileMenu(page, '第 2 言語…', 'ファイル');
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
  await expect(second(page)).toHaveAccessibleName(/Description/);
  await expect(second(page)).toHaveAttribute('lang', 'de');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect(second(page)).toHaveAccessibleName(/説明/);
  await expect(second(page)).toHaveAttribute('lang', 'de');
});
