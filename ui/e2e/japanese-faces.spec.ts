// The Japanese faces on demand (#1124): the web application starts with the
// Latin and mono faces only. An English case opens without the Japanese
// faces ever being asked for; the interface turned to Japanese, or a case
// whose text needs them, fetches them, and such a case is drawn only once
// they are in, with the geometry it has when they came at the start.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const JAPANESE = /IBMPlexSansJP-(Regular|SemiBold)[^/]*\.(woff2|ttf)$/;

/** The page's state, as the e2e build reports it. */
async function hook(page: Page) {
  return page.evaluate(() => window.__assuranceForge);
}

/** The Japanese faces' files the page has asked for so far. */
function watched(page: Page): string[] {
  const asked: string[] = [];
  page.on('request', (request) => {
    if (JAPANESE.test(new URL(request.url()).pathname)) asked.push(request.url());
  });
  return asked;
}

/** The layout gallery's Japanese case with its English texts taken out: every text in Japanese, in either interface. */
function japaneseOnly(): Buffer {
  const text = readFileSync('../testdata/sacm/gallery-japanese.sacm.xmi', 'utf8').replace(/<value lang="en" content="[^"]*" \/>/g, '');
  return Buffer.from(text);
}

/** The drawn nodes' places and sizes, by id, and their texts' lines. */
async function geometry(page: Page) {
  const state = await hook(page);
  return state?.diagram?.diagram.nodes.map((node) => ({ id: node.id, shape: node.shape, text: node.text.map((line) => [line.text, line.x, line.baseline, line.width]) }));
}

/** Whether the page holds the Japanese measured face of `weight`, loaded. */
async function hasJapaneseFace(page: Page, weight: number) {
  return page.evaluate((weight) => [...document.fonts].some((face) => face.family.replaceAll('"', '') === 'DATUM Measured Sans JP' && face.weight === String(weight) && face.status === 'loaded'), weight);
}

test('an English case opens without the Japanese faces being asked for', async ({ page }) => {
  const asked = watched(page);
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  // Time for anything late to have been asked.
  await page.waitForLoadState('networkidle');
  expect(asked).toEqual([]);
  expect(await hasJapaneseFace(page, 400)).toBe(false);
});

test('the interface turned to Japanese fetches the Japanese faces', async ({ page }) => {
  const asked = watched(page);
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  expect(asked).toEqual([]);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect.poll(() => hasJapaneseFace(page, 400)).toBe(true);
  expect(await hasJapaneseFace(page, 600)).toBe(true);
  expect(asked).toHaveLength(2);
  expect((await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
});

test('a Japanese case waits for the Japanese faces, then is drawn as when they came at the start', async ({ page, context }) => {
  // The faces at the start: the interface in Japanese.
  await page.goto('/?lang=ja');
  await expect(page.getByTestId('welcome')).toBeVisible();
  expect(await hasJapaneseFace(page, 600)).toBe(true);
  await page.getByTestId('open-file').setInputFiles({ name: 'japanese.sacm.xmi', mimeType: 'application/xml', buffer: japaneseOnly() });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const atStart = await geometry(page);
  expect(atStart?.length).toBeGreaterThan(5);

  // In English, fetched once the case wants them: held back until let go.
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await context.route(JAPANESE, async (route) => {
    await released;
    await route.continue();
  });
  const fresh = await context.newPage();
  const asked = watched(fresh);
  await fresh.goto('/?lang=en');
  await expect(fresh.getByTestId('welcome')).toBeVisible();
  expect(asked).toEqual([]);
  await fresh.getByTestId('open-file').setInputFiles({ name: 'japanese.sacm.xmi', mimeType: 'application/xml', buffer: japaneseOnly() });
  // Asked for, and nothing drawn while they are on their way: the open says it waits for them.
  await expect.poll(() => asked.length).toBe(2);
  await expect(fresh.getByTestId('opening-card')).toContainText('Loading the Japanese fonts');
  expect((await hook(fresh))?.diagram ?? null).toBeNull();
  release();
  await expect.poll(async () => (await hook(fresh))?.revision).toBe(1);
  expect(await hasJapaneseFace(fresh, 400)).toBe(true);
  await expect(fresh.getByTestId('opening-card')).toHaveCount(0);
  expect(await geometry(fresh)).toEqual(atStart);
});

test('an English case opened while the faces come for the interface does not say it waits for them', async ({ page, context }) => {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await context.route(JAPANESE, async (route) => {
    await released;
    await route.continue();
  });
  const asked = watched(page);
  // Each phase of the open slowed, so its progress is shown.
  await page.goto('/?lang=en&slowOpen=600');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  await expect.poll(() => asked.length).toBe(2);
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/sacm_example_core_argument.sacm.xmi');
  const card = page.getByTestId('opening-card');
  await expect(card).toBeVisible();
  // Through the open's phases the faces are still on their way, and the
  // open says its own phases, not theirs, for as long as it is shown.
  let seen = 0;
  for (let i = 0; i < 12; i += 1) {
    // eslint-disable-next-line no-restricted-syntax -- a probe of whether the card is still shown, not a wait for it.
    const said = await card.textContent({ timeout: 100 }).catch(() => null);
    if (said === null) break;
    expect(said).not.toContain('日本語フォントを読み込んでいます');
    seen += 1;
    await page.waitForTimeout(150);
  }
  expect(seen).toBeGreaterThan(0);
  release();
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
});

test('an English case with characters the Japanese faces lack does not ask for them', async ({ page }) => {
  // An emoji, a tab and a zero-width space, which no measured face has.
  const text = readFileSync('../testdata/sacm/sacm_example_core_argument.sacm.xmi', 'utf8').replace('The braking function', 'The braking &#128512;&#9;&#8203; function');
  const asked = watched(page);
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByTestId('open-file').setInputFiles({ name: 'emoji.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await page.waitForLoadState('networkidle');
  expect(asked).toEqual([]);
  expect((await hook(page))?.diagram?.diagram.nodes.some((node) => node.text.some((line) => line.text.includes('\u{1F600}')))).toBe(true);
});

/** View ▸ Appearance ▸ Language ▸ 日本語. */
async function toJapanese(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
}

test('the switch to Japanese finishes when the faces cannot be fetched, for a case that does not want them', async ({ page, context }) => {
  await context.route(JAPANESE, (route) => route.abort());
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  const before = (await hook(page))?.diagram?.layout ?? 0;
  await toJapanese(page);
  // Laid out again in the Japanese interface, and no failure said.
  await expect.poll(async () => (await hook(page))?.diagram?.layout ?? 0).toBeGreaterThan(before);
  expect((await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await expect(page.getByText('日本語フォントを読み込めませんでした')).toHaveCount(0);
});

test('the switch to Japanese with nothing open says when the faces cannot be fetched', async ({ page, context }) => {
  await context.route(JAPANESE, (route) => route.abort());
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await toJapanese(page);
  await expect(page.getByText('日本語フォントを読み込めませんでした。', { exact: true })).toBeVisible();
});
