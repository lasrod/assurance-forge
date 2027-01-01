// A node's further descriptions in Element Properties (#1364, decided by the
// maintainer on 17 December 2026): the descriptions after the statement,
// which the diagram does not draw, shown under it as "Description 2" and
// on, in English and the case's second language, each with its (?); none is
// added (#2017). The "⋯" on a description's first field removes it whole.
// Each change is one edit and one undo step, and the saved file keeps the
// descriptions' order and languages.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { openWithDescriptions } from './further';
import { showLanguage } from './language-switch';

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

/** What Ctrl+S downloads, whatever the interface's language. */
async function savedByKey(page: Page) {
  const [download] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('ControlOrMeta+s')]);
  return readFileSync((await download.path())!, 'utf8');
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
  // None is added (#2017).
  await expect(page.getByRole('button', { name: /^Add/ })).toHaveCount(0);
  await page.getByTestId('element-description-tip').click();
  await expect(page.getByText('Kept in the file and shown here; not drawn on the diagram.')).toBeVisible();
  await page.keyboard.press('Escape');
  await showLanguage(page, 'JA');
  await expect(page.getByTestId('element-description-2-second')).toHaveValue(SECOND_JA);
});

test('a description removed whole from its menu: one undo step, the focus on the statement after the last', async ({ page }) => {
  await opened(page);
  await selectG1(page);
  const menu = removeMenu(page, 2);
  await expect(menu).toHaveAccessibleName('Actions for Description 2, all its languages');
  await menu.click();
  await page.getByRole('menuitem', { name: 'Remove description 2', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-description-2')).toHaveCount(0);
  await expect(status(page)).toContainText('Description 2 removed.');
  await expect(page.getByTestId('element-statement')).toBeFocused();
  expect(descriptionsOfG1(await saved(page))).toHaveLength(1);
  await undo(page);
  await expect(page.getByTestId('element-description-2')).toHaveValue(SECOND_EN);
  await showLanguage(page, 'JA');
  await expect(page.getByTestId('element-description-2-second')).toHaveValue(SECOND_JA);
});

test('in Japanese, labelled 説明 2, its text set in Japanese alone', async ({ page }) => {
  await opened(page, 'ja');
  await selectG1(page, 'ja');
  await expect(page.getByTestId('element-descriptions')).toContainText('説明 2');
  const japanese = page.getByTestId('element-description-2-second');
  await japanese.fill('変更した説明');
  await japanese.blur();
  await expect.poll(() => revision(page)).toBe(2);
  expect(descriptionsOfG1(await savedByKey(page))[1]).toEqual([`en:${SECOND_EN}`, 'ja:変更した説明']);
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

test('a description removed while a clear that moves the others is on its way is the one asked', async ({ page }) => {
  await holding(page, 'setDescriptionText');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3, 4 and 5 in English alone.
  await openWithDescriptions(page, ['Third', 'Fourth', 'Fifth']);
  await selectG1(page);
  // Description 3 cleared, which removes it; its answer held.
  await page.getByTestId('element-description-3').fill('');
  await page.getByTestId('element-description-3').blur();
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  // Description 4 removed from its menu before the clear is answered: Fourth
  // is named by its key, wherever the clear moves it.
  await removeMenu(page, 4).click();
  await page.getByRole('menuitem', { name: 'Remove description 4', exact: true }).click();
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(3);
  expect(descriptionsOfG1(await saved(page)).slice(1).map((values) => values.join(' '))).toEqual([`en:${SECOND_EN} ja:${SECOND_JA}`, 'en:Fifth']);
});

test('a description typed in as an undo brings back one before it keeps what is typed, and the one brought back its own', async ({ page }) => {
  await holding(page, 'undo');
  await opened(page);
  await selectG1(page);
  // G1: Description 2 from the file, then 3 and 4 in English alone.
  await openWithDescriptions(page, ['Third', 'Fourth']);
  await selectG1(page);
  // Description 3 removed, Fourth in its place; its Undo asked, and held.
  await removeMenu(page, 3).click();
  await page.getByRole('menuitem', { name: 'Remove description 3', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-description-3')).toHaveValue('Fourth');
  await undo(page);
  await expect.poll(() => page.evaluate(() => window.__heldCalls!.count())).toBe(1);
  // Fourth typed in, not applied, the focus kept in its field as the undo
  // is answered (as the desktop's own menu leaves it).
  const fourth = page.getByTestId('element-description-3');
  await fourth.fill('Fourth, typed');
  await page.evaluate(() => window.__heldCalls!.release(false));
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-description-3')).toHaveValue('Third');
  await expect(page.getByTestId('element-description-4')).toHaveValue('Fourth, typed');
  await expect(page.getByTestId('element-description-4')).toBeFocused();
  await page.getByTestId('element-description-4').blur();
  await expect.poll(() => revision(page)).toBe(4);
  expect(descriptionsOfG1(await saved(page)).slice(2).map((values) => values.join(' '))).toEqual(['en:Third', 'en:Fourth, typed']);
});

