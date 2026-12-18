// A case's texts in English and one second language (#837, #523; LG1 to
// LG8 of docs/roadmap/languages.md, and the interface design accepted on 13
// December 2026). A description is a field for English and one for the
// second language; typing in one never replaces or mislabels the other. A
// name and its language are one value: the choice comes before the text,
// and a commit that changes the language says the name it replaced, with
// Undo. Values in other languages are shown read only; a text with no
// language is read as English, and tagged only when it is edited (#1307).
// The page always passes the language it edits: with the Japanese interface on
// a case in English and German, the second language is German, and nothing
// is refused as a language not of the two (AF-EDIT-127). A case with no
// second language offers Add a language… under its first text, and one
// chosen for the session is second-language.spec.ts's (#1322).

import { expect, test, type Page } from '@playwright/test';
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
  await expect(japanese).toHaveValue('');
  await expect(japanese).toHaveAttribute('lang', 'ja');
  // The interface's language is the second: no Add a language… (#1322).
  await expect(page.getByTestId('element-add-language')).toHaveCount(0);
  // Each field is named by its language, in the interface's language.
  await expect(english).toHaveAccessibleName('説明 EN（英語）');
  await expect(japanese).toHaveAccessibleName('説明 JA（日本語）');
  // The diagram shows the English, the interface being Japanese: said on that field (LG5).
  await expect(page.getByTestId('element-statement-shown')).toContainText('表示中');
  await expect(english).toHaveAccessibleDescription(/図に表示中/);
  await typeIn(page, 'element-statement-second', 'ブレーキシステムは規定の距離以内で車両を停止させる。');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english).toHaveValue('The braking system stops the vehicle within the stated distance.');
  await expect(japanese).toHaveValue('ブレーキシステムは規定の距離以内で車両を停止させる。');
  // The diagram now shows the Japanese: no field says another is shown.
  await expect(page.getByTestId('element-statement-shown')).toHaveCount(0);
  await expect(status(page)).not.toContainText(REFUSED_JA);
  // One undo step takes the Japanese away and keeps the English.
  await page.getByRole('menuitem', { name: '編集', exact: true }).click();
  await page.getByRole('menu', { name: '編集' }).getByRole('menuitem', { name: '元に戻す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(japanese).toHaveValue('');
  await expect(english).toHaveValue('The braking system stops the vehicle within the stated distance.');
});

test('an English-only case in the English interface is edited as before: one untagged description, no language choice on the name', async ({ page }) => {
  await opened(page, ENGLISH_ONLY);
  await select(page, 'G1');
  await expect(page.getByTestId('element-statement')).toHaveAccessibleName('Description');
  await expect(page.getByTestId('element-statement-second')).toHaveCount(0);
  await expect(page.getByRole('radiogroup', { name: 'Name language' })).toHaveCount(0);
  // With no second language, one is offered under the first text (#1322).
  await expect(page.getByTestId('element-add-language')).toHaveText('Add a language…');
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

test('in the Japanese interface a name with no language is chosen as English, its text in the English field', async ({ page }) => {
  await opened(page, UNTAGGED, 'ja');
  await select(page, 'G1');
  const choice = page.getByRole('radiogroup', { name: '名前の言語' });
  await expect(choice.getByRole('radio')).toHaveCount(2);
  await expect(choice.getByRole('radio', { name: 'EN 英語', exact: true })).toBeChecked();
  await expect(page.getByTestId('element-name')).toHaveAttribute('lang', 'en');
  await expect(page.getByTestId('element-statement')).toHaveValue('Das Bremssystem hält das Fahrzeug innerhalb des angegebenen Weges an.');
  await expect(page.getByTestId('element-statement-second')).toHaveValue('');
  await expect(page.getByTestId('element-statement-other')).toHaveCount(0);
  // Chosen as Japanese, the name is tagged so: one edit.
  await choice.getByRole('radio', { name: '日本語' }).check();
  await page.getByTestId('element-name').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-name')).toHaveAttribute('lang', 'ja');
});

test('a name typed with the Japanese choice takes Japanese, as one edit; the popup says the English name was replaced, and its Undo restores it', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  const choice = page.getByRole('radiogroup', { name: '名前の言語' });
  await expect(choice.getByRole('radio', { name: 'EN 英語', exact: true })).toBeChecked();
  await expect(name).toHaveAttribute('lang', 'en');
  // The choice comes before the text; the two are one draft.
  await choice.getByRole('radio', { name: '日本語' }).check();
  await expect(name).toHaveAttribute('lang', 'ja');
  await name.fill('制動は十分に安全である');
  await expect.poll(() => revision(page)).toBe(1);
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('制動は十分に安全である');
  await expect(choice.getByRole('radio', { name: '日本語' })).toBeChecked();
  const popup = consequence(page);
  await expect(popup).toContainText('英語の名前を置き換えました');
  await popup.getByRole('button', { name: '元に戻す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(name).toHaveValue('Braking is acceptably safe');
  await expect(choice.getByRole('radio', { name: '英語' })).toBeChecked();
  await expect(status(page)).not.toContainText(REFUSED_JA);
});

test('the same text with the other language re-tags the name; Escape puts back both text and choice', async ({ page }) => {
  await opened(page, ENGLISH_ONLY, 'ja');
  await select(page, 'G2');
  const name = page.getByTestId('element-name');
  const choice = page.getByRole('radiogroup', { name: '名前の言語' });
  await name.fill('Typed and not applied');
  await choice.getByRole('radio', { name: '日本語' }).check();
  await page.keyboard.press('Escape');
  await expect(name).toHaveValue('Stopping distance is met');
  await expect(choice.getByRole('radio', { name: '英語' })).toBeChecked();
  await expect.poll(() => revision(page)).toBe(1);
  // A changed choice alone re-tags the name: one edit.
  await choice.getByRole('radio', { name: '日本語' }).check();
  await name.focus();
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('Stopping distance is met');
  await expect(name).toHaveAttribute('lang', 'ja');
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

test('a name with its language refused as the field is left stays, marked, and the status line says why (#1300)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Tab');
  await expect(status(page)).toHaveText(`Nothing changed. ${UNHELD_REASON}`);
  await expect(status(page)).not.toHaveAttribute('aria-hidden', 'true');
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  await expect.poll(() => nothingChanged(page)).toEqual([`Nothing changed. ${UNHELD_REASON}`]);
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

test('Enter on a name with its language refused and kept sends nothing again; changed, it is sent and can be taken (#1300, lasrod/datum-ui#255)', async ({ page }) => {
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
  // Enter again on the same draft is no new decision: DATUM's field sends
  // a refused draft only once it has changed (lasrod/datum-ui#255).
  const nameSends = () => page.evaluate(() => (window as { nameSends?: number }).nameSends ?? 0);
  expect(await nameSends()).toBe(1);
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await page.waitForTimeout(300);
  expect(await nameSends()).toBe(1);
  expect(await revision(page)).toBe(1);
  await name.fill('Braking is always safe');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('Braking is always safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
});

/** How many names this page has sent to the core. */
const namesSent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'setText').length);

test('Enter on a name with its language refused as the field was left sends nothing again: the field says why (#1300, lasrod/datum-ui#255)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Tab');
  await expect(status(page)).toHaveText(`Nothing changed. ${UNHELD_REASON}`);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  expect(await namesSent(page)).toBe(1);
  expect(await errorsHeard(page)).toEqual([]);
  // Back in the field, Enter on the same name: answered at the field, not sent to the core.
  await name.focus();
  await name.press('Enter');
  await expect.poll(() => errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  // And again: DATUM's field now remembers the refusal, and says nothing more.
  await name.press('Enter');
  await name.press('Tab');
  await expect(name).not.toBeFocused();
  expect(await namesSent(page)).toBe(1);
  expect(await errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  expect(await revision(page)).toBe(1);
});

test('Enter on a name with its language refused and kept, in a panel drawn anew, sends nothing again (#1300, #1251)', async ({ page }) => {
  await opened(page, SEVERAL);
  await listenToStatus(page);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill(UNHELD);
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect.poll(() => errorsHeard(page)).toEqual([`Error: ${UNHELD_REASON}`]);
  expect(await namesSent(page)).toBe(1);
  // A narrower tier: DATUM's Workspace draws the panel anew (#1251), and its field remembers nothing.
  await name.evaluate((element) => element.setAttribute('data-before', ''));
  await page.setViewportSize({ width: 1000, height: 900 });
  await expect(page.locator('[data-before]')).toHaveCount(0);
  await expect(name).toHaveValue(UNHELD);
  await name.focus();
  await name.press('Enter');
  await name.press('Enter');
  await name.press('Tab');
  await expect(name).not.toBeFocused();
  await expect(name).toHaveValue(UNHELD);
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await expect(name).toHaveAccessibleDescription(UNHELD_ERROR);
  expect(await namesSent(page)).toBe(1);
  expect(await nothingChanged(page)).toEqual([]);
  expect(await revision(page)).toBe(1);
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

async function fromEditMenu(page: Page, item: 'Undo' | 'Redo') {
  await page.getByRole('menubar', { name: 'Menu' }).getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menuitem', { name: item }).click();
}

test('a name with its language refused and kept is asked again once the case has changed, and can be taken (#1300)', async ({ page }) => {
  await refuseNameSent(page, 1);
  await opened(page, SEVERAL);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  expect(await namesCounted(page)).toBe(1);
  // The case changes elsewhere: the refusal was about the case as it stood.
  await typeIn(page, 'element-statement', 'The vehicle stops within the stated distance.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
  await name.focus();
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await namesCounted(page)).toBe(2);
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
});

test('a name with its language refused and kept is no longer marked once it is the name stored (#1300)', async ({ page }) => {
  await refuseNameSent(page, 2);
  await opened(page, SEVERAL);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  const before = await name.inputValue();
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await fromEditMenu(page, 'Undo');
  await expect(name).toHaveValue(before);
  const undone = await revision(page);
  // The same name again, refused this time, and kept.
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  expect(await namesCounted(page)).toBe(2);
  // Redo makes it the name stored: nothing is refused any more.
  await fromEditMenu(page, 'Redo');
  await expect.poll(() => revision(page)).not.toBe(undone);
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
  await name.focus();
  await name.press('Enter');
  await name.press('Tab');
  await expect(name).not.toHaveAttribute('aria-invalid');
  await expect(name).not.toHaveAccessibleDescription(/Error/);
  expect(await namesCounted(page)).toBe(2);
});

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

test('a name with its language refused and kept, brought back after the case changed, is not marked and Enter asks again (#1300)', async ({ page }) => {
  await refuseNameSent(page, 1);
  await opened(page, SEVERAL);
  await select(page, 'G1');
  const name = page.getByTestId('element-name');
  await name.fill('Braking is safe');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  // Another node, changed while the name kept is away from the page.
  await select(page, 'G2');
  await typeIn(page, 'element-statement', 'The braking is tested.');
  await expect.poll(() => revision(page)).toBe(2);
  await select(page, 'G1');
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
  expect(await namesCounted(page)).toBe(1);
  await name.focus();
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await namesCounted(page)).toBe(2);
  await expect(name).toHaveValue('Braking is safe');
  await expect(name).not.toHaveAttribute('aria-invalid');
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
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleName('Description DE, German');
  const others = page.getByTestId('element-statement-other');
  await expect(others).toHaveCount(2);
  await expect(others.nth(0)).toContainText("La distance d'arrêt est respectée sur route sèche et plane.");
  await expect(others.nth(0).locator('[lang="fr"]')).toHaveCount(1);
  await expect(others.nth(1)).toContainText('Stops within the stated distance.');
  await expect(others.nth(1)).toContainText('no language');
  // Read only: neither is a control, nor a Tab stop.
  await expect(others.locator('input, textarea')).toHaveCount(0);
  // A name in German: the choice offers English and German, German checked.
  const choice = page.getByRole('radiogroup', { name: 'Name language' });
  await expect(choice.getByRole('radio')).toHaveCount(2);
  // Each named by what is seen, then by what it stands for (lasrod/datum-ui#182, WCAG 2.5.3).
  await expect(choice.getByRole('radio', { name: 'EN English', exact: true })).not.toBeChecked();
  await expect(choice.getByRole('radio', { name: 'DE German', exact: true })).toBeChecked();
  // Editing the English keeps the other values.
  await typeIn(page, 'element-statement', 'The stopping distance is met on a dry road.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-statement-second')).toHaveValue('Der Anhalteweg wird auf trockener, ebener Straße eingehalten.');
  await expect(others).toHaveCount(2);
  // G3 holds German alone: the diagram shows it, and its field says so (LG5).
  await select(page, 'G3');
  await expect(page.getByTestId('element-statement')).toHaveValue('');
  await expect(page.getByTestId('element-statement-shown')).toContainText('Shown');
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleDescription(/Shown in the diagram/);
});

test('the Japanese interface on a case in English and German writes German and English, never Japanese: nothing is refused (AF-EDIT-127)', async ({ page }) => {
  await opened(page, SEVERAL, 'ja');
  await select(page, 'G1');
  await expect(page.getByTestId('element-statement-second')).toHaveAccessibleName('説明 DE（ドイツ語）');
  await typeIn(page, 'element-statement-second', 'Die Bremsanlage hält das Fahrzeug an.');
  await expect.poll(() => revision(page)).toBe(2);
  await typeIn(page, 'element-statement', 'The braking system stops the vehicle.');
  await expect.poll(() => revision(page)).toBe(3);
  // A name: English (its own) and German offered; the interface's Japanese is not one of the two.
  const choice = page.getByRole('radiogroup', { name: '名前の言語' });
  await expect(choice.getByRole('radio')).toHaveCount(2);
  await typeIn(page, 'element-name', 'Braking is safe');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(page.getByTestId('element-statement-second')).toHaveValue('Die Bremsanlage hält das Fahrzeug an.');
  await expect(page.getByTestId('element-statement')).toHaveValue('The braking system stops the vehicle.');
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
  await page.getByRole('dialog').getByRole('checkbox', { name: /^CL\.1 / }).check();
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
