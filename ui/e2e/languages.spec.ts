// A case's texts in English and one second language (#837, #523; LG1 to
// LG8 of docs/roadmap/languages.md, and the interface design accepted on 13
// December 2026). A description is a field for English and one for the
// second language; typing in one never replaces or mislabels the other. A
// name holds one language: in another than the one shown it is read only,
// and one written in its place says the name it replaced, with Undo. One
// switch chooses the language of every text in the panel (#1454). Values in other languages are shown read only; a text with no
// language is read as English, and tagged only when it is edited (#1307).
// The page always passes the language it edits: with the Japanese interface on
// a case in English and German, the second language is German, and nothing
// is refused as a language not of the two (AF-EDIT-127). A
// second language chosen for the session is second-language.spec.ts's
// (#1322).

import { expect, test, type Page } from '@playwright/test';
import { languageRadio, showLanguage } from './language-switch';
import { consequence } from './patterns';
import { listenToStatus, statusHeard } from './status-said';
import { wait } from './waits';

const ENGLISH_ONLY = 'languages-en.sacm.xmi';
const SEVERAL = 'languages.sacm.xmi';
const UNTAGGED = 'untagged.sacm.xmi';
const REFUSED_EN = 'Texts here are written in English and one second language; this language is neither. Nothing was changed.';
const REFUSED_JA = 'ここの文は英語ともう 1 つの言語で書きます。この言語はそのどちらでもないため、変更していません。';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, sample: string, language: 'en' | 'ja' = 'en') {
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

/** The menu of the name's field, at its label row's end. */
const nameMenu = (page: Page) => page.locator('.af-text-property', { has: page.getByTestId('element-name') }).locator('.datum-field-label-action');

/** Types `text` in place of a field's and leaves it with Tab, which applies it. */
async function typeIn(page: Page, testId: string, text: string) {
  const field = page.getByTestId(testId);
  await field.fill(text);
  await field.press('Tab');
}

test('an English-only case in the Japanese interface: a Japanese description is added beside the English, which is kept', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G1');
  const english = page.getByTestId('element-statement');
  const japanese = page.getByTestId('element-statement-second');
  await expect(english).toHaveValue('The braking system stops the vehicle within the stated distance.');
  await expect(english).toHaveAttribute('lang', 'en');
  // Each field is named by its language, in the interface's language.
  await expect(english).toHaveAccessibleName('説明 EN（英語）');
  // The diagram shows the English, the interface being Japanese: said on that field (LG5).
  await expect(page.getByTestId('element-statement-shown')).toContainText('表示中');
  await expect(english).toHaveAccessibleDescription(/図に表示中/);
  // In Japanese, an empty field, and the English under it, read only.
  await showLanguage(page, 'JA');
  const held = page.getByTestId('element-statement-held');
  await expect(english).toHaveCount(0);
  await expect(japanese).toHaveValue('');
  await expect(japanese).toHaveAttribute('lang', 'ja');
  await expect(japanese).toHaveAccessibleName('説明 JA（日本語）');
  await expect(japanese).toHaveAccessibleDescription(/英語で書かれています/);
  await expect(held).toContainText('The braking system stops the vehicle within the stated distance.');
  await expect(held).toContainText('表示中');
  await expect(held.locator('input, textarea')).toHaveCount(0);
  await typeIn(page, 'element-statement-second', 'ブレーキシステムは規定の距離以内で車両を停止させる。');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(held).toHaveCount(0);
  await expect(japanese).toHaveValue('ブレーキシステムは規定の距離以内で車両を停止させる。');
  // The diagram now shows the Japanese: no field says another is shown.
  await expect(page.getByTestId('element-statement-shown')).toHaveCount(0);
  await expect(status(page)).not.toContainText(REFUSED_JA);
  // One undo step takes the Japanese away and keeps the English.
  await page.getByRole('menuitem', { name: '編集', exact: true }).click();
  await page.getByRole('menu', { name: '編集' }).getByRole('menuitem', { name: '元に戻す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(japanese).toHaveValue('');
  await expect(held).toContainText('The braking system stops the vehicle within the stated distance.');
  await showLanguage(page, 'EN');
  await expect(english).toHaveValue('The braking system stops the vehicle within the stated distance.');
});

test('an English-only case in the English interface is edited as before: one untagged description, no language choice on the name', async ({ page }) => {
  await opened(page, ENGLISH_ONLY);
  await select(page, 'G1');
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName('Description');
  await expect(page.getByTestId('element-statement-second')).toHaveCount(0);
  await expect(page.getByTestId('language-switch')).toHaveCount(0);
  // A second language is the case's choice, in the File menu: nothing here offers one.
  await expect(page.getByTestId('element-properties').getByRole('button', { name: /language/i })).toHaveCount(0);
  await typeIn(page, 'element-statement', 'The vehicle stops within the stated distance.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-statement')).toHaveValue('The vehicle stops within the stated distance.');
  await expect(status(page)).not.toContainText(REFUSED_EN);
});

test('a text with no language is shown as English, and the file changes only when it is edited (#1307)', async ({ page }) => {
  await opened(page, UNTAGGED);
  await select(page, 'G1');
  // One field, the English one, holding the untagged text: no row in no language.
  const statement = page.getByTestId('element-statement');
  await expect(statement).toHaveValue('Das Bremssystem hält das Fahrzeug innerhalb des angegebenen Weges an.');
  await expect(page.getByTestId('element-statement-other')).toHaveCount(0);
  // Reading it changed nothing.
  await select(page, 'Sn1');
  await expect.poll(() => revision(page)).toBe(1);
  await select(page, 'G1');
  // Edited, it is written in place, not beside it.
  await typeIn(page, 'element-statement', 'The braking system stops the vehicle within the stated distance.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(statement).toHaveValue('The braking system stops the vehicle within the stated distance.');
  await expect(page.getByTestId('element-statement-other')).toHaveCount(0);
  // Beside a value tagged English, an untagged one is still a row in no language.
  await select(page, 'G2');
  await expect(page.getByTestId('element-statement')).toHaveValue('Braking is safe on a wet road.');
  await expect(page.getByTestId('element-statement-other')).toContainText('no language');
});

test('in the Japanese interface a name with no language is read as English, and Mark as Japanese tags it', async ({ page }) => {
  await opened(page, UNTAGGED, 'ja');
  await select(page, 'G1');
  // The file holds no Japanese: the switch starts on English, or every field would be empty.
  await expect(languageRadio(page, 'EN')).toBeChecked();
  const name = page.getByTestId('element-name');
  await expect(name).toHaveAttribute('lang', 'en');
  await expect(page.getByTestId('element-statement')).toHaveValue('Das Bremssystem hält das Fahrzeug innerhalb des angegebenen Weges an.');
  await expect(page.getByTestId('element-statement-other')).toHaveCount(0);
  const stored = await name.inputValue();
  await nameMenu(page).click();
  await page.getByRole('menuitem', { name: '日本語に設定', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(2);
  // The switch follows the name, and the focus is in it.
  await expect(languageRadio(page, 'JA')).toBeChecked();
  await expect(name).toHaveAttribute('lang', 'ja');
  await expect(name).toHaveValue(stored);
  await expect(name).toBeFocused();
  const popup = consequence(page);
  await expect(popup).toContainText('名前の言語を日本語にしました。');
  await popup.getByRole('button', { name: '元に戻す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  // Undone, the switch stays: the name is a row, and its command has the focus.
  await expect(languageRadio(page, 'JA')).toBeChecked();
  await expect(page.getByTestId('element-name-held')).toContainText(stored);
  await expect(page.getByTestId('element-name-replace')).toBeFocused();
});

test('a name in the other language is read only; replaced, it is one edit, the popup says so, and its Undo restores it', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G1');
  await showLanguage(page, 'JA');
  const name = page.getByTestId('element-name');
  const held = page.getByTestId('element-name-held');
  await expect(name).toHaveCount(0);
  await expect(held).toContainText('Braking is acceptably safe');
  await expect(held.locator('[lang="en"]')).toHaveCount(1);
  const replace = page.getByRole('button', { name: '日本語の名前に置き換える' });
  // Escape, or leaving it empty, replaces nothing.
  await replace.click();
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('');
  await expect(name).toHaveAttribute('lang', 'ja');
  await expect(name).toHaveAccessibleDescription(/英語の名前を置き換えます/);
  await name.press('Escape');
  await expect(name).toHaveCount(0);
  await expect(replace).toBeFocused();
  await replace.click();
  await expect(name).toBeFocused();
  await name.press('Tab');
  await expect(name).toHaveCount(0);
  await expect.poll(() => revision(page)).toBe(1);
  await replace.click();
  await name.fill('制動は十分に安全である');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('制動は十分に安全である');
  await expect(name).toBeFocused();
  await expect(held).toHaveCount(0);
  const popup = consequence(page);
  await expect(popup).toContainText('英語の名前を置き換えました');
  // At the name: under its field, clear of the switch.
  const at = (await name.boundingBox())!;
  await expect.poll(async () => Math.abs((await popup.boundingBox())!.y - (at.y + at.height))).toBeLessThanOrEqual(16);
  await popup.getByRole('button', { name: '元に戻す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(held).toContainText('Braking is acceptably safe');
  await expect(status(page)).not.toContainText(REFUSED_JA);
});

test('what is typed when the switch is used is applied in the language it was typed in', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G1');
  await page.getByTestId('element-statement').fill('The vehicle stops.');
  await showLanguage(page, 'JA');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-statement-second')).toHaveValue('');
  await expect(page.getByTestId('element-statement-held')).toContainText('The vehicle stops.');
  await page.getByTestId('element-statement-second').fill('車両は停止する。');
  await showLanguage(page, 'EN');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-statement')).toHaveValue('The vehicle stops.');
  await showLanguage(page, 'JA');
  await expect(page.getByTestId('element-statement-second')).toHaveValue('車両は停止する。');
  // Another node is shown in the same language: a choice of the panel, not of the node.
  await select(page, 'G2');
  await expect(languageRadio(page, 'JA')).toBeChecked();
  await expect(page.getByTestId('element-statement-second')).toHaveValue('');
});

/** Selects the first row of the Argument Navigator. */
const firstRow = (page: Page) => page.getByRole('tree', { name: /^(Argument Navigator|論証ナビゲーター)$/ }).getByRole('treeitem').first().click();

test('Tab from a missing text written keeps the focus, on the menu that is now the field’s', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G1');
  await showLanguage(page, 'JA');
  await page.getByTestId('element-name-replace').click();
  await typeIn(page, 'element-name', '制動');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-name-held')).toHaveCount(0);
  await expect(nameMenu(page)).toBeFocused();
  await typeIn(page, 'element-statement-second', '停止する。');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-statement-held')).toHaveCount(0);
  await expect(page.locator('.af-text-property', { has: page.getByTestId('element-statement-second') }).locator('.datum-field-label-action')).toBeFocused();
});

test('Mark as Japanese marks the name just typed, not the one it replaced', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${ENGLISH_ONLY}&theme=light&lang=ja&slowTexts=800`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill('Braking is safe');
  await nameMenu(page).click();
  await page.getByRole('menuitem', { name: '日本語に設定', exact: true }).click();
  await expect.poll(() => revision(page), { timeout: wait(10_000) }).toBe(3);
  await expect(name).toHaveAttribute('lang', 'ja');
  await expect(name).toHaveValue('Braking is safe');
});

test('in a narrow, low window, Shift+Tab up the panel leaves nothing focused under the switch', async ({ page }) => {
  await opened(page, SEVERAL);
  await select(page, 'G1');
  await page.setViewportSize({ width: 320, height: 640 });
  await page.locator('.datum-rail, .datum-workspace').getByRole('button', { name: 'Element', exact: true }).filter({ visible: true }).first().click();
  const bar = page.getByTestId('language-switch');
  await expect(bar).toBeVisible();
  await page.getByTestId('element-review').getByRole('button').last().focus();
  for (let press = 0; press < 25; press += 1) {
    await page.keyboard.press('Shift+Tab');
    const seen = await page.evaluate(() => {
      const at = document.activeElement!;
      const bar = document.querySelector('.af-language-switch')!;
      if (bar.contains(at) || !bar.parentElement!.contains(at)) return null;
      return at.getBoundingClientRect().bottom - bar.getBoundingClientRect().bottom;
    });
    if (seen === null) break;
    expect(seen).toBeGreaterThan(0);
  }
  await expect(bar.locator(':focus')).toHaveCount(1);
});

test('the switch starts on Japanese for a file that holds it in the Japanese interface, and an interface change does not move it', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi', 'ja');
  await firstRow(page);
  await expect(languageRadio(page, 'JA')).toBeChecked();
  await expect(page.getByTestId('element-statement-second')).toHaveValue(/安全/);
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  await expect(page.getByTestId('language-switch')).toContainText('Language');
  await expect(languageRadio(page, 'JA')).toBeChecked();
});

test('the switch stays in view as the panel scrolls, and does not cover the field the focus goes to', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi');
  await page.setViewportSize({ width: 1280, height: 420 });
  await firstRow(page);
  const bar = page.getByTestId('language-switch');
  await expect(page.getByTestId('element-identifier')).toBeVisible();
  const top = (await bar.boundingBox())!.y;
  await page.getByTestId('element-review').getByRole('button').last().focus();
  await expect.poll(async () => (await page.getByTestId('element-identifier').boundingBox())!.y).toBeLessThan(top);
  expect(Math.abs((await bar.boundingBox())!.y - top)).toBeLessThanOrEqual(1);
  for (const field of ['element-statement', 'element-name']) {
    await page.getByTestId(field).focus();
    const under = (await bar.boundingBox())!;
    await expect.poll(async () => (await page.getByTestId(field).boundingBox())!.y).toBeGreaterThanOrEqual(under.y + under.height);
  }
});

const UNHELD = `Braking${String.fromCharCode(0xffff)} is safe`;
const UNHELD_REASON = 'The text holds a character a file cannot hold, such as a control character. Remove it and try again.';
/** The field's description holds the reason as its error, after its hint. */
const UNHELD_ERROR = new RegExp(`Error: ${UNHELD_REASON.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`);
const nothingChanged = async (page: Page) => (await statusHeard(page)).filter((text) => text.startsWith('Nothing changed'));
/** What the field's live region said of the refusal. */
const errorsHeard = async (page: Page) => (await statusHeard(page)).filter((text) => text.startsWith('Error:'));

test('a name with its language refused on Enter stays, marked, with the reason beside it, said once; leaving it sends nothing again; Escape puts it back (#1300)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  const stored = await name.inputValue();
  // U+FFFF: a character a file cannot hold, refused for what it is.
  await name.fill(UNHELD);
  await name.press('Enter');
  await expect(status(page)).toHaveText(`Nothing changed. ${UNHELD_REASON}`);
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  await expect(name).toBeFocused();
  // DATUM's field says it; the status line shows it, quiet.
  expect((await statusHeard(page)).filter((text) => text.includes('character'))).toEqual([`Error: ${UNHELD_REASON}`]);
  // Left, the name refused stays, marked, and is not sent to the core
  // again, nor said again; nor when it is left again.
  for (let leave = 0; leave < 2; leave += 1) {
    await name.focus();
    await name.press('Tab');
    await expect(name).not.toBeFocused();
    await expect(name).toHaveValue(UNHELD);
    await expect(name).toHaveAttribute('aria-invalid', 'true');
    await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  }
  expect(await nothingChanged(page)).toEqual([]);
  expect(await errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  await name.focus();
  await name.press('Escape');
  await expect(name).toHaveValue(stored);
  await expect(name).not.toHaveAttribute('aria-invalid');
  await expect.poll(() => revision(page)).toBe(1);
});

test('a name with its language refused as the field is left stays, marked, and says why once (#1300)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Tab');
  await expect(status(page)).toHaveText(`Nothing changed. ${UNHELD_REASON}`);
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  // Said once, at the field, as the identifier's is; the status line shows it, quiet.
  await expect.poll(() => errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  expect(await nothingChanged(page)).toEqual([]);
});

test('a name with its language refused and kept stays marked when the panel is drawn anew, and leaving it sends nothing again (#1300)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  // A narrower tier: DATUM's Workspace draws the panel anew (#1251).
  await name.evaluate((element) => element.setAttribute('data-before', ''));
  await page.setViewportSize({ width: 1000, height: 900 });
  await expect(page.locator('[data-before]')).toHaveCount(0);
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  await name.focus();
  await name.press('Tab');
  await expect(name).not.toBeFocused();
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  expect(await nothingChanged(page)).toEqual([]);
  // Said once, as it was refused: not as the panel was drawn anew, nor as it was left.
  expect(await errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  await expect.poll(() => revision(page)).toBe(1);
});

test('Enter on a name with its language refused and kept sends it again, and it can then be taken (#1300)', async ({ page }) => {
  // The first name sent goes to an element the core has not, which it refuses; the next goes as asked.
  await page.addInitScript(() => {
    let first = true;
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string; args?: unknown[] } | null;
      if (message?.method === 'setText' && message.args?.[1] === 'name') (window as { nameSends?: number }).nameSends = ((window as { nameSends?: number }).nameSends ?? 0) + 1;
      if (message?.method !== 'setText' || message.args?.[1] !== 'name' || !first) return Reflect.apply(send, this, args);
      first = false;
      return Reflect.apply(send, this, [{ ...message, args: ['no-such-element', ...message.args.slice(1)] }, ...args.slice(1)]);
    } as typeof send;
  });
  await opened(page, SEVERAL);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveValue('Braking is safe');
  const nameSends = () => page.evaluate(() => (window as { nameSends?: number }).nameSends ?? 0);
  expect(await nameSends()).toBe(1);
  // Asked again, as the identifier's field does: this time the core takes it.
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  expect(await nameSends()).toBe(2);
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
});

/** Refuses the name sent `at`th (counted from 1) by sending it to an element the core has not. */
async function refuseNameSent(page: Page, at: number) {
  await page.addInitScript((refused) => {
    let count = 0;
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string; args?: unknown[] } | null;
      if (message?.method !== 'setText' || message.args?.[1] !== 'name') return Reflect.apply(send, this, args);
      count += 1;
      (window as { nameSends?: number }).nameSends = count;
      if (count !== refused) return Reflect.apply(send, this, args);
      return Reflect.apply(send, this, [{ ...message, args: ['no-such-element', ...message.args.slice(1)] }, ...args.slice(1)]);
    } as typeof send;
  }, at);
}

/** How many names were sent, counted by `refuseNameSent`: a statement is sent by the same call. */
const namesCounted = (page: Page) => page.evaluate(() => (window as { nameSends?: number }).nameSends ?? 0);

test('a name with its language refused and kept is never applied as its panel goes, after the case has changed (#1300)', async ({ page }) => {
  await refuseNameSent(page, 1);
  await opened(page, SEVERAL);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  // The case changes, then another node is chosen: the name kept goes with its panel, not applied.
  await typeIn(page, 'element-statement', 'The vehicle stops within the stated distance.');
  await expect.poll(() => revision(page)).toBe(2);
  await select(page, 'G2');
  await page.waitForTimeout(300);
  expect(await namesCounted(page)).toBe(1);
  expect(await revision(page)).toBe(2);
  await select(page, 'G1');
  expect(await namesCounted(page)).toBe(1);
  expect(await revision(page)).toBe(2);
});

test('a name refused after more was typed keeps what was typed since, and the status line says the refusal (#1300)', async ({ page }) => {
  // The answer comes after the typing.
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SEVERAL}&theme=light&lang=en&slowTexts=1500`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await select(page, 'G1');
  await listenToStatus(page);
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Enter');
  await name.press('End');
  await page.keyboard.type(' now');
  await expect(status(page)).toHaveText(`Nothing changed. ${UNHELD_REASON}`, { timeout: wait(10_000) });
  await expect(name).toHaveValue(`${UNHELD} now`);
  await expect(name).not.toHaveAttribute('aria-invalid');
  await expect(status(page)).not.toHaveAttribute('aria-hidden', 'true');
  await expect.poll(() => nothingChanged(page)).toEqual([`Nothing changed. ${UNHELD_REASON}`]);
});

test('a case in English, German and French: German is the second language, French and the untagged value are shown read only and kept', async ({ page }) => {
  await opened(page, SEVERAL);
  await select(page, 'G2');
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName('Description EN, English');
  const others = page.getByTestId('element-statement-other');
  await expect(others).toHaveCount(2);
  await expect(others.nth(0)).toContainText("La distance d'arrêt est respectée sur route sèche et plane.");
  await expect(others.nth(0).locator('[lang="fr"]')).toHaveCount(1);
  await expect(others.nth(1)).toContainText('Stops within the stated distance.');
  await expect(others.nth(1)).toContainText('no language');
  // Read only: neither is a control, nor a Tab stop.
  await expect(others.locator('input, textarea')).toHaveCount(0);
  // A name in German, with English shown: read only.
  await expect(page.getByTestId('element-name-held').locator('[lang="de"]')).toHaveCount(1);
  await expect(page.getByTestId('element-name-replace')).toHaveText('Replace with an English name');
  const choice = page.getByRole('group', { name: 'Language', exact: true }).or(page.getByRole('radiogroup', { name: 'Language', exact: true }));
  await expect(choice.getByRole('radio')).toHaveCount(2);
  // Each named by what is seen, then by what it stands for (lasrod/datum-ui#182, WCAG 2.5.3).
  await expect(choice.getByRole('radio', { name: 'EN English', exact: true })).toBeChecked();
  await expect(choice.getByRole('radio', { name: 'DE German', exact: true })).not.toBeChecked();
  // Editing the English keeps the other values.
  await typeIn(page, 'element-statement', 'The stopping distance is met on a dry road.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(others).toHaveCount(2);
  await showLanguage(page, 'DE');
  await expect(page.getByTestId('element-statement-second')).toHaveValue('Der Anhalteweg wird auf trockener, ebener Straße eingehalten.');
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleName('Description DE, German');
  await expect(page.getByTestId('element-name')).toHaveAttribute('lang', 'de');
  await expect(others).toHaveCount(2);
  // G3 holds German alone: the diagram shows it, and its field says so (LG5).
  await select(page, 'G3');
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleDescription(/Shown in the diagram/);
  await showLanguage(page, 'EN');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  await expect(page.getByTestId('element-statement-held')).toContainText('Shown');
});

test('the Japanese interface on a case in English and German writes German and English, never Japanese: nothing is refused (AF-EDIT-127)', async ({ page }) => {
  await opened(page, SEVERAL, 'ja');
  await select(page, 'G1');
  await expect(languageRadio(page, 'EN')).toBeChecked();
  await showLanguage(page, 'DE');
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleName('説明 DE（ドイツ語）');
  await typeIn(page, 'element-statement-second', 'Die Bremsanlage hält das Fahrzeug an.');
  await expect.poll(() => revision(page)).toBe(2);
  await showLanguage(page, 'EN');
  await typeIn(page, 'element-statement', 'The braking system stops the vehicle.');
  await expect.poll(() => revision(page)).toBe(3);
  // English and German offered; the interface's Japanese is not one of the two.
  await expect(page.getByTestId('language-switch').getByRole('radio')).toHaveCount(2);
  await typeIn(page, 'element-name', 'Braking is safe');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(page.getByTestId('element-statement')).toHaveValue('The braking system stops the vehicle.');
  await showLanguage(page, 'DE');
  await expect(page.getByTestId('element-statement-second')).toHaveValue('Die Bremsanlage hält das Fahrzeug an.');
  await expect(status(page)).not.toContainText(REFUSED_JA);
});

// #1171 (WCAG 3.1.2, Language of Parts): outside Element Properties too, a
// case's text in another language than the interface's is in a span of its
// own with its `lang`, so a screen reader reads it in that language; the
// row's other words keep the interface's.
test('each list gives a name or statement its own language: the Navigator, the Case Explorer, the Evidence tab and the Review tab', async ({ page }) => {
  await opened(page, SEVERAL);
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  const g2 = navigator.getByRole('treeitem', { name: /Bremsen ist hinreichend sicher/ }).first();
  await expect(g2.locator('[lang="de"]')).toHaveText('Bremsen ist hinreichend sicher');
  // Only the name: the row, and its identifier, keep the interface's language.
  await expect(g2).not.toHaveAttribute('lang', /./);
  await expect(g2.locator('.af-tree-meta')).not.toHaveAttribute('lang', /./);
  await expect(navigator.getByRole('treeitem', { name: /Wet road/ }).first().locator('[lang="en"]')).toHaveText('Wet road');

  await expect(page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^Braking/ }).locator('[lang="en"]')).toHaveText('Braking');

  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  const sn1 = page.getByRole('grid', { name: 'Evidence' }).locator('tbody tr[data-id="Sn1"]');
  await expect(sn1.locator('[lang="de"]')).toHaveText('Bremsprüfung auf nasser Straße');
  // What it cites: its class in the interface's words, its name in French.
  await expect(sn1.locator('[lang="fr"]')).toHaveText("Rapport d'essai de freinage sur route mouillée");
  await expect(sn1).toContainText('Artifact “');

  // A finding's detail shows its element's statement as the diagram does: G3's, held in German alone.
  await navigator.getByRole('treeitem', { name: /Wet road/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  const review = /^Review( ?\(\d+\))?$/;
  await page.getByRole('tab', { name: review }).or(page.locator('.datum-rail').getByRole('button', { name: review })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await expect(page.getByTestId('review-finding-statement').locator('[lang="de"]')).toHaveText('Auf nasser Straße wird der Anhalteweg eingehalten.');
});

// #1190 (WCAG 3.1.2): the other places a case's text is shown give it its
// language too: the Claims and evidence tab, a proposal's words in the
// Review tab, Element Properties' term and terms, and Use pattern…'s texts.
test('the Claims and evidence tab and a proposal in the Review tab give each text its own language', async ({ page }) => {
  await opened(page, SEVERAL);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Claims and evidence', exact: true }).click();
  await page.keyboard.press('Escape');
  const pairing = page.getByRole('grid', { name: 'Claims and evidence' }).locator('tbody tr').filter({ hasText: 'Bremsprüfung' });
  await expect(pairing.locator('[lang="de"]')).toHaveText(['Bremsprüfung auf nasser Straße']);
  await expect(pairing.locator('[lang="en"]')).toHaveText(['Wet road']);
  // The identifiers keep the interface's language.
  await expect(pairing.locator('.datum-mono')).toHaveText(['G3', 'Sn1']);
  await expect(pairing.locator('.datum-mono[lang], .datum-mono [lang]')).toHaveCount(0);

  // A proposal writing G3's German statement: quoted in German.
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  await navigator.getByRole('treeitem', { name: /Wet road/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await showLanguage(page, 'DE');
  await typeIn(page, 'element-statement-second', 'Auf nasser Straße hält das Fahrzeug an.');
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  const review = /^Review( ?\(\d+\))?$/;
  await page.getByRole('tab', { name: review }).or(page.locator('.datum-rail').getByRole('button', { name: review })).filter({ visible: true }).first().click();
  const panel = page.getByTestId('review-panel');
  await panel.getByRole('radio', { name: /^Proposals / }).click();
  await panel.getByTestId('review-list').getByRole('option', { name: /^P1 / }).click();
  await expect(page.getByTestId('review-proposal-quote')).toHaveText(['Auf nasser Straße hält das Fahrzeug an.']);
  await expect(page.getByTestId('review-proposal-quote')).toHaveAttribute('lang', 'de');
});

test("Element Properties gives a term context's term, and a node's terms, their own language", async ({ page }) => {
  await opened(page, 'terms.sacm.xmi');
  await select(page, 'C1');
  // The term's name has no `lang` in the file: read as English (#1307), whatever the interface's.
  await expect(page.getByTestId('element-term').locator('[lang="en"]')).toHaveText('Hazard');
  await select(page, 'G2');
  const hazard = page.getByTestId('element-terms').locator('[data-term="term_hazard"]');
  // A term's text is in no language (LG7); its name, with none, is read as English (#1307), as its definition is.
  await expect(hazard.locator('dt [lang=""]')).toHaveText(['hazard']);
  await expect(hazard.locator('dt [lang="en"]')).toHaveText(['Hazard']);
  await expect(hazard.locator('.af-term-definition')).toHaveAttribute('lang', 'en');
});
