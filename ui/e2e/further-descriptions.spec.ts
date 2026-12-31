// A node's further descriptions in Element Properties (#1364, decided by the
// maintainer on 17 December 2026): the descriptions after the statement,
// which the diagram does not draw, shown under it as "Description 2" and
// on, in English and the case's second language. "Add a description" puts
// an empty set in its place, which a text applied in one of its fields
// makes a description; the "⋯" on a description's first field removes it
// whole. Each is one edit and one undo step, and the saved file keeps the
// descriptions' order and languages.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';
import { wait } from './waits';

const SAMPLE = 'oasc-ja.sacm.xmi';
const SECOND_EN = 'Top-level safety claim for the autonomous vehicle deployment';
const SECOND_JA = '自動運転車の導入に関する最上位の安全主張';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const status = (page: Page) => page.getByTestId('status');
/** The "⋯" that removes description `place`, DATUM's field menu at its first field's label row's end. */
const removeMenu = (page: Page, place: number) =>
  page.locator('.af-text-property', { has: page.getByTestId(`element-description-${place}`) }).locator('.datum-field-label-action');

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Selects G1, the top goal, from the Argument Navigator's first row. */
async function selectG1(page: Page, language: 'en' | 'ja' = 'en') {
  const tree = page.getByRole('tree', { name: language === 'en' ? 'Argument Navigator' : '論証ナビゲーター' });
  await tree.getByRole('treeitem').first().click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('G1');
}

async function undo(page: Page) {
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
}

async function redo(page: Page) {
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Redo' }).click();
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

/** G1's descriptions in a saved file, in order, each its values as `lang:content`. */
function descriptionsOfG1(file: string): string[][] {
  const element = /<argumentElement xmi:type="sacm:Claim" xmi:id="G1">([\s\S]*?)<\/argumentElement>/.exec(file);
  if (!element) return [];
  return [...element[1].matchAll(/<description[^>]*>([\s\S]*?)<\/description>/g)].map(([, body]) =>
    [...body.matchAll(/<value(?: lang="([^"]*)")? content="([^"]*)"/g)].map(([, lang, content]) => `${lang ?? ''}:${content}`),
  );
}

test('G1’s second description is shown under its statement in both languages, not marked as shown on the diagram', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  await expect(page.getByTestId('element-statement')).toHaveValue('The autonomous vehicle is safe enough to deploy.');
  await expect(page.getByTestId('element-description-2')).toHaveValue(SECOND_EN);
  await expect(page.getByTestId('element-descriptions')).toContainText('Description 2');
  await expect(page.getByTestId('element-description-2-shown')).toHaveCount(0);
  await expect(page.getByTestId('element-description-tip')).toHaveCount(1);
  await expect(page.getByTestId('element-description-add')).toHaveText('Add a description');
  await showLanguage(page, 'JA');
  await expect(page.getByTestId('element-description-2-second')).toHaveValue(SECOND_JA);
});

test('a description added, its Japanese set, each one edit and one undo step; saved in order with its languages', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  // An empty set in its place, the focus in its English field.
  const english = page.getByTestId('element-description-3');
  const japanese = page.getByTestId('element-description-3-second');
  await expect(english).toBeFocused();
  await expect(page.getByTestId('element-description-add')).toHaveCount(0);
  await english.fill('Scope: public roads');
  // Leaving it for the switch applies the text: the set is the description now.
  await showLanguage(page, 'JA');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Description 3 added.');
  await japanese.fill('範囲：公道');
  await page.getByTestId('element-description-2-second').focus();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toContainText('Description 3 changed.');
  await expect(page.getByTestId('element-description-add')).toHaveCount(1);
  const file = await saved(page);
  expect(descriptionsOfG1(file)).toEqual([
    ['en:The autonomous vehicle is safe enough to deploy.', 'ja:自動運転車は導入するのに十分安全である。'],
    [`en:${SECOND_EN}`, `ja:${SECOND_JA}`],
    ['en:Scope: public roads', 'ja:範囲：公道'],
  ]);
  // Undo takes back the Japanese, then the description.
  await undo(page);
  await expect(japanese).toHaveValue('');
  await showLanguage(page, 'EN');
  await expect(english).toHaveValue('Scope: public roads');
  await undo(page);
  await expect(page.getByTestId('element-description-3')).toHaveCount(0);
  await expect(page.getByTestId('element-description-2')).toHaveValue(SECOND_EN);
});

test('an empty set left makes nothing, and Escape takes it away back to the button', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  await expect(page.getByTestId('element-description-3')).toBeFocused();
  await page.getByTestId('element-statement').focus();
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  await page.getByTestId('element-description-add').click();
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  await expect(page.getByTestId('element-description-add')).toBeFocused();
  // Its menu opens on the set, which stays while it is open, and takes it away.
  await page.getByTestId('element-description-add').click();
  await removeMenu(page, 3).click();
  await expect(page.getByRole('menuitem', { name: 'Remove description 3', exact: true })).toBeVisible();
  await expect(page.getByTestId('element-description-new')).toHaveCount(1);
  await page.getByRole('menuitem', { name: 'Remove description 3', exact: true }).click();
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  await expect(page.getByTestId('element-description-add')).toBeFocused();
  expect(await revision(page)).toBe(1);
});

test('a description removed whole from its menu: one undo step, the focus on the add button after the last', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  const menu = removeMenu(page, 2);
  await expect(menu).toHaveAccessibleName('Actions for Description 2, all its languages');
  await menu.click();
  await page.getByRole('menuitem', { name: 'Remove description 2', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-description-2')).toHaveCount(0);
  await expect(status(page)).toContainText('Description 2 removed.');
  await expect(page.getByTestId('element-description-add')).toBeFocused();
  expect(descriptionsOfG1(await saved(page))).toHaveLength(1);
  await undo(page);
  await expect(page.getByTestId('element-description-2')).toHaveValue(SECOND_EN);
  await showLanguage(page, 'JA');
  await expect(page.getByTestId('element-description-2-second')).toHaveValue(SECOND_JA);
});

test('in Japanese, labelled 説明 2, and a description added starts in the Japanese field', async ({ page }) => {
  await opened(page, 'ja');
  await selectG1(page, 'ja');
  await expect(page.getByTestId('element-descriptions')).toContainText('説明 2');
  await page.getByTestId('element-description-add').click();
  await expect(page.getByTestId('element-description-3-second')).toBeFocused();
  await page.getByTestId('element-description-3-second').fill('範囲：公道');
  await page.getByTestId('element-statement-second').focus();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('説明 3 を追加しました。');
});

test('a set typed in and left for another node is added to its own node, and the other shows none', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Left for another node');
  // Another node chosen without applying: the field's leaving applies it to G1.
  const tree = page.getByRole('tree', { name: 'Argument Navigator' });
  await tree.getByRole('treeitem', { name: /^Goal 3\b/ }).first().click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-identifier')).toHaveValue('G3');
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  await expect(page.getByTestId('element-description-add')).toBeVisible();
  await selectG1(page);
  await expect(page.getByTestId('element-description-3')).toHaveValue('Left for another node');
});

declare global {
  interface Window {
    /** The calls of the method held, until let go: as they were asked, or of a revision long past, which the core refuses. */
    __heldCalls?: { release: (refused: boolean) => void; count: () => number };
  }
}

/** Holds each call of `method` (or of each of them) to the core until let go, in the order asked, as dialog-focus.spec.ts does. */
async function holding(page: Page, method: string | string[]) {
  await page.addInitScript((method) => {
    const held = Array.isArray(method) ? method : [method];
    const send = Worker.prototype.postMessage;
    let waiting: Array<() => void> = [];
    let count = 0;
    window.__heldCalls = {
      release: () => {
        const now = waiting;
        waiting = [];
        for (const each of now) each();
      },
      count: () => count,
    };
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string } | null;
      if (!held.includes(message?.method ?? '')) return Reflect.apply(send, this, args);
      count += 1;
      waiting.push(() => Reflect.apply(send, this, args));
    } as typeof send;
  }, method);
}

test('a set’s second language applied before its add is answered is that description’s, not another', async ({ page }) => {
  await holding(page, 'addDescription');
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Scope');
  await showLanguage(page, 'JA');
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  await page.getByTestId('element-description-3-second').fill('範囲');
  await page.keyboard.press('Tab');
  // The Japanese waits for the add: no second add is sent.
  await page.waitForTimeout(300);
  expect(await page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-description-3-second')).toHaveValue('範囲');
  await expect(page.getByTestId('element-description-4-second')).toHaveCount(0);
  expect(descriptionsOfG1(await saved(page)).at(-1)).toEqual(['en:Scope', 'ja:範囲']);
});

test('a description removed while a clear that moves the others is on its way is the one asked', async ({ page }) => {
  await holding(page, 'setDescriptionText');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3, 4 and 5 in English alone.
  for (const [at, text] of [[3, 'Third'], [4, 'Fourth'], [5, 'Fifth']] as const) {
    await page.getByTestId('element-description-add').click();
    await page.getByTestId(`element-description-${at}`).fill(text);
    await page.keyboard.press('Tab');
    await expect.poll(() => revision(page)).toBe(at - 1);
    await expect(page.getByTestId(`element-description-${at}`)).toHaveValue(text);
  }
  // Description 3 cleared, which removes it; its answer held.
  await page.getByTestId('element-description-3').fill('');
  await page.getByTestId('element-description-3').blur();
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  // Description 4 removed from its menu before the clear is answered: Fourth
  // is named by its key, wherever the clear moves it.
  await removeMenu(page, 4).click();
  await page.getByRole('menuitem', { name: 'Remove description 4', exact: true }).click();
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(6);
  expect(descriptionsOfG1(await saved(page)).slice(1).map((values) => values.join(' '))).toEqual([`en:${SECOND_EN} ja:${SECOND_JA}`, 'en:Fifth']);
});

test('an edit of a description sent after a remove and an add on their way is made on it, never on the one added', async ({ page }) => {
  await holding(page, ['removeDescription', 'addDescription', 'setDescriptionText']);
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3 and 4 in English alone.
  for (const [at, text] of [[3, 'Third'], [4, 'Fourth']] as const) {
    await page.getByTestId('element-description-add').click();
    await page.getByTestId(`element-description-${at}`).fill(text);
    await page.keyboard.press('Tab');
    await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(at - 2);
    await page.evaluate(() => window.__heldCalls!.release(false));
    await expect.poll(() => revision(page)).toBe(at - 1);
  }
  // Description 2 removed, its answer held: the page still shows three.
  await removeMenu(page, 2).click();
  await page.getByRole('menuitem', { name: 'Remove description 2', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(3);
  // A description added, X, and held: the node will have three again.
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-5').fill('X');
  await page.keyboard.press('Tab');
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(4);
  // Fourth, still Description 4 on the page, edited before either is answered.
  await page.getByTestId('element-description-4').fill('Fourth, changed');
  await page.getByTestId('element-description-4').blur();
  // Sent at once, it is held behind them; let go, the three are made in turn.
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(5);
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(6);
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  expect(descriptionsOfG1(await saved(page)).slice(1).map((values) => values.join(' '))).toEqual(['en:Third', 'en:Fourth, changed', 'en:X']);
});

test('a set typed in while an undo brings a description back keeps its text for a new one, never over that one', async ({ page }) => {
  await holding(page, 'undo');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3 and 4 in English alone.
  for (const [at, text] of [[3, 'Third'], [4, 'Fourth']] as const) {
    await page.getByTestId('element-description-add').click();
    await page.getByTestId(`element-description-${at}`).fill(text);
    await page.keyboard.press('Tab');
    await expect.poll(() => revision(page)).toBe(at - 1);
  }
  // Description 4 removed; its Undo asked, and held.
  await removeMenu(page, 4).click();
  await page.getByRole('menuitem', { name: 'Remove description 4', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(4);
  await undo(page);
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  // A set opened and typed in, not applied, as the undo is answered.
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-4').fill('Scope');
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect(page.getByTestId('element-description-4')).toHaveValue('Fourth');
  // The set is a new one still, after the description brought back.
  await expect(page.getByTestId('element-description-new')).toHaveCount(1);
  await expect(page.getByTestId('element-description-5')).toHaveValue('Scope');
  await page.getByTestId('element-description-5').blur();
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  expect(descriptionsOfG1(await saved(page)).slice(2).map((values) => values.join(' '))).toEqual(['en:Third', 'en:Fourth', 'en:Scope']);
});

test('a description typed in as an undo brings back one before it keeps what is typed, and the one brought back its own', async ({ page }) => {
  await holding(page, 'undo');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3 and 4 in English alone.
  for (const [at, text] of [[3, 'Third'], [4, 'Fourth']] as const) {
    await page.getByTestId('element-description-add').click();
    await page.getByTestId(`element-description-${at}`).fill(text);
    await page.keyboard.press('Tab');
    await expect.poll(() => revision(page)).toBe(at - 1);
  }
  // Description 3 removed, Fourth in its place; its Undo asked, and held.
  await removeMenu(page, 3).click();
  await page.getByRole('menuitem', { name: 'Remove description 3', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(4);
  await expect(page.getByTestId('element-description-3')).toHaveValue('Fourth');
  await undo(page);
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  // Fourth typed in, not applied, the focus kept in its field as the undo
  // is answered (as the desktop's own menu leaves it).
  const fourth = page.getByTestId('element-description-3');
  await fourth.fill('Fourth, typed');
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(5);
  await expect(page.getByTestId('element-description-3')).toHaveValue('Third');
  await expect(page.getByTestId('element-description-4')).toHaveValue('Fourth, typed');
  await expect(page.getByTestId('element-description-4')).toBeFocused();
  await page.getByTestId('element-description-4').blur();
  await expect.poll(() => revision(page)).toBe(6);
  expect(descriptionsOfG1(await saved(page)).slice(2).map((values) => values.join(' '))).toEqual(['en:Third', 'en:Fourth, typed']);
});

test('a save asked while a set’s add is on its way holds the second language too', async ({ page }) => {
  await holding(page, 'addDescription');
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Scope');
  await showLanguage(page, 'JA');
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  await page.getByTestId('element-description-3-second').fill('範囲');
  // Saved from the Japanese field, before the add is answered.
  const download = page.waitForEvent('download', { timeout: wait(15_000) }).catch(() => null);
  await page.keyboard.press('Control+s');
  await page.waitForTimeout(300);
  await page.evaluate(() => window.__heldCalls!.release(false));
  // Saved once both are made: never "the case changed while it was being saved".
  await expect(status(page)).toContainText('Downloaded oasc-ja.sacm.xmi.');
  const file = readFileSync((await (await download)!.path())!, 'utf8');
  expect(descriptionsOfG1(file).at(-1)).toEqual(['en:Scope', 'ja:範囲']);
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('modified')).toHaveCount(0);
});

test('an undo pressed while a set’s add is on its way takes back that add, not the edit before it', async ({ page }) => {
  await holding(page, 'addDescription');
  await opened(page);
  await selectG1(page);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Third');
  await page.keyboard.press('Tab');
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(2);
  // Description 3 removed, then Scope added in its place, its add held.
  await removeMenu(page, 3).click();
  await page.getByRole('menuitem', { name: 'Remove description 3', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Scope');
  await page.keyboard.press('Tab');
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(2);
  await undo(page);
  // Nothing is undone before the add is answered: Third stays removed.
  await page.waitForTimeout(300);
  expect(await revision(page)).toBe(3);
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(5);
  expect(descriptionsOfG1(await saved(page)).slice(2)).toEqual([]);
});

test('a set whose add is answered after a redo brought a description back becomes its own description, never that one (#1379)', async ({ page }) => {
  await holding(page, 'addDescription');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3 and 4 in English alone.
  for (const [at, text] of [[3, 'Third'], [4, 'Fourth']] as const) {
    await page.getByTestId('element-description-add').click();
    await page.getByTestId(`element-description-${at}`).fill(text);
    await page.keyboard.press('Tab');
    await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(at - 2);
    await page.evaluate(() => window.__heldCalls!.release(false));
    await expect.poll(() => revision(page)).toBe(at - 1);
  }
  // Fourth undone: the set opens in its place.
  await undo(page);
  await expect.poll(() => revision(page)).toBe(4);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-4').fill('Scope');
  await page.keyboard.press('Tab');
  // Its add held in the worker.
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(3);
  // A redo before the add is answered brings Fourth back: one more
  // description, as the add will make. An undo waits for the add instead.
  await redo(page);
  await expect.poll(() => revision(page)).toBe(5);
  await expect(page.getByTestId('element-description-4')).toHaveValue('Fourth');
  // The set is still the user's, after Fourth, with Scope in it; a draft
  // typed in its Japanese field, not applied.
  await expect(page.getByTestId('element-description-new')).toHaveCount(1);
  await expect(page.getByTestId('element-description-5')).toHaveValue('Scope');
  await showLanguage(page, 'JA');
  await page.getByTestId('element-description-5-second').fill('範囲');
  // The add let go: the set becomes Scope, its draft and focus kept.
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(6);
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  await expect(page.getByTestId('element-description-4-held')).toContainText('Fourth');
  await expect(page.getByTestId('element-description-4-second')).toHaveValue('');
  await expect(page.getByTestId('element-description-5-held')).toContainText('Scope');
  await expect(page.getByTestId('element-description-5-second')).toHaveValue('範囲');
  await expect(page.getByTestId('element-description-5-second')).toBeFocused();
  // Left, the draft is Scope's Japanese, not Fourth's.
  await page.getByTestId('element-description-5-second').blur();
  await expect.poll(() => revision(page)).toBe(7);
  expect(descriptionsOfG1(await saved(page)).slice(2).map((values) => values.join(' '))).toEqual(['en:Third', 'en:Fourth', 'en:Scope ja:範囲']);
});
