// The web application updated while a page is open (#1568): the page says a
// new version is available once it is returned to, or once a file it fetches
// late did not come, and never reloads by itself. Reload asks about changes
// not saved first. A fetch that failed says which it was: the update, or
// the connection.

import { readFileSync } from 'node:fs';
import { expect, test, type BrowserContext, type Page } from '@playwright/test';

const SAMPLE = '/?sample=sacm_example_core_argument.sacm.xmi';
const status = (page: Page) => page.getByTestId('status');
const notice = (page: Page) => page.getByTestId('new-version');
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge);

/** The site has another build than the page's from now on. */
const deployed = (context: BrowserContext) => context.route('**/version.json', (route) => route.fulfill({ json: { version: '9.0.0', commit: 'f'.repeat(40), date: '2030-01-01' } }));

/** The page returned to, `minutes` after it was opened. */
async function returned(page: Page, minutes: number) {
  await page.evaluate((minutes) => {
    const at = Date.now() + minutes * 60_000;
    Date.now = () => at;
    window.dispatchEvent(new Event('focus'));
  }, minutes);
}

async function reload(page: Page) {
  await notice(page).click();
  await page.getByTestId('new-version-reload').click();
}

/** Marks this load of the page, so a reload shows. */
const mark = (page: Page) => page.evaluate(() => void Object.assign(window, { sameLoad: true }));
const sameLoad = (page: Page) => page.evaluate(() => 'sameLoad' in window).catch(() => true);

async function newCase(page: Page) {
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(async () => (await hook(page))?.diagram?.diagram.nodes.length).toBe(1);
  // Changed, so there is something to lose: a Strategy under G1, from the Element menu.
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('ArrowDown');
  await page.getByRole('menubar').getByRole('menuitem', { name: 'Element' }).click();
  await page.getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect(page.getByTestId('modified')).toBeVisible();
}

test('says so once the page is returned to after a while, asking the site nothing before, and reloads only when told', async ({ page, context }) => {
  let asked = 0;
  await deployed(context);
  page.on('request', (request) => (asked += request.url().endsWith('/version.json') ? 1 : 0));
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await mark(page);
  await returned(page, 5);
  expect(asked).toBe(0);
  await expect(notice(page)).toHaveCount(0);
  await returned(page, 40);
  await expect(notice(page)).toHaveText('New version available');
  await expect(page.getByTestId('new-version-announced')).toHaveText('New version available');
  expect(asked).toBe(1);
  await notice(page).click();
  // Nothing is open, so nothing is said to close.
  await expect(page.getByTestId('new-version-popup').locator('p')).toHaveText(['Assurance Forge has been updated since this page was opened. Reload the page to use the new version.']);
  expect(await sameLoad(page)).toBe(true);
  await context.unrouteAll();
  await page.getByTestId('new-version-reload').click();
  await expect.poll(() => sameLoad(page)).toBe(false);
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test('says nothing where the site has this build', async ({ page }) => {
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  const answered = page.waitForResponse('**/version.json');
  await returned(page, 40);
  await (await answered).finished();
  await expect(notice(page)).toHaveCount(0);
});

test('Reload with a new case never saved: Cancel keeps it, Save downloads it whole and then reloads', async ({ page, context }) => {
  await page.goto('/?lang=en');
  await newCase(page);
  await mark(page);
  await deployed(context);
  await returned(page, 40);
  await reload(page);
  const dialog = page.getByRole('alertdialog');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('modified')).toBeVisible();
  await reload(page);
  // The browser asks nothing of its own.
  page.on('dialog', () => expect(true, 'the browser asked').toBe(false));
  const downloading = page.waitForEvent('download');
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  const download = await downloading;
  const text = readFileSync(await download.path(), 'utf8');
  // Whole, with the Strategy in it.
  expect(text).toContain('ArgumentReasoning');
  expect(text.trimEnd()).toMatch(/<\/[\w:]+>$/);
  await expect.poll(() => sameLoad(page)).toBe(false);
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('Reload with changes the user chose not to save asks once, and offers no copy of them after', async ({ page, context }) => {
  await page.goto('/?lang=en');
  await newCase(page);
  await mark(page);
  await deployed(context);
  await returned(page, 40);
  page.on('dialog', () => expect(true, 'the browser asked').toBe(false));
  await reload(page);
  await page.getByRole('alertdialog').getByRole('button', { name: 'Don’t save' }).click();
  await expect.poll(() => sameLoad(page)).toBe(false);
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
});

const UPDATED = {
  en: 'This could not be loaded: Assurance Forge has been updated since this page was opened. Reload the page.',
  ja: '読み込めませんでした。このページを開いた後に Assurance Forge が更新されました。ページを再読み込みしてください。',
} as const;

/** Each file fetched late: which it is, what asks for it, and what is said where only the connection is at fault. */
const LATE: Array<{ name: string; file: string | RegExp; at: string; ask: (page: Page) => Promise<void>; said: (page: Page) => ReturnType<Page['locator']>; connection: string | RegExp }> = [
  {
    name: 'the example',
    file: '**/assets/*.xmi',
    at: '/?',
    ask: (page) => page.getByTestId('welcome').getByRole('button').first().click(),
    said: status,
    connection: 'The example could not be loaded. Check the connection and try again.',
  },
  {
    name: 'the exporter',
    file: '**/af_export_wasm*.wasm',
    at: `${SAMPLE}&`,
    ask: async (page) => {
      await expect.poll(async () => (await hook(page))?.drawn?.nodes).toBe(8);
      await page.getByRole('menubar').getByRole('menuitem').first().click();
      await page.getByRole('menuitem', { name: /^(Export|エクスポート|書き出し)/ }).click();
      await page.getByRole('menuitem', { name: /SVG/ }).click();
      await page.getByRole('dialog').getByRole('button', { name: /^(Export|エクスポート|書き出)/ }).click();
    },
    said: status,
    connection: /check the connection and try again/,
  },
  {
    name: 'the licences',
    file: '**/licences.json',
    at: '/?',
    ask: async (page) => {
      await page.getByRole('menubar').getByRole('menuitem').last().click();
      await page.getByRole('menuitem', { name: /Assurance Forge/ }).last().click();
    },
    said: (page) => page.getByTestId('about').locator('p.datum-meta'),
    connection: 'The list of licences could not be read.',
  },
];

for (const { name, file, at, ask, said, connection } of LATE) {
  for (const language of ['en', 'ja'] as const) {
    test(`${name}, gone with the build before, says the update (${language})`, async ({ page, context }) => {
      await context.route(file, (route) => route.fulfill({ status: 404, body: 'gone' }));
      await deployed(context);
      await page.goto(`${at}lang=${language}`);
      await ask(page);
      await expect(said(page)).toHaveText(UPDATED[language]);
      await expect(notice(page)).toBeAttached();
    });
  }
  test(`${name}, not to be had for the connection, says that`, async ({ page, context }) => {
    await context.route(file, (route) => route.abort());
    await context.route('**/version.json', (route) => route.abort());
    await page.goto(`${at}lang=en`);
    await ask(page);
    await expect(said(page)).toHaveText(connection);
    await expect(notice(page)).toHaveCount(0);
  });
}

test('the Japanese fonts, gone with the build before, say the update; the connection is not blamed for it', async ({ page, context }) => {
  await context.route(/IBMPlexSansJP-/, (route) => route.fulfill({ status: 404, body: 'gone' }));
  const turn = async () => {
    await page.goto('/?lang=en');
    await expect(page.getByTestId('welcome')).toBeVisible();
    await page.getByRole('menuitem', { name: 'View', exact: true }).click();
    await page.getByRole('menuitem', { name: 'Appearance' }).click();
    await page.getByRole('menuitem', { name: 'Language' }).click();
    await page.getByRole('menuitemradio', { name: '日本語' }).click();
  };
  await turn();
  await expect(status(page)).toHaveText('日本語フォントを読み込めませんでした。');
  await deployed(context);
  await turn();
  await expect(status(page)).toHaveText(UPDATED.ja);
  await expect(notice(page)).toHaveText('新しいバージョンがあります');
});
