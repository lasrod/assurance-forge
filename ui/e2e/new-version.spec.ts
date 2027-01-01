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
  // Nothing is open, so nothing is said to close. Read as the popup opens: its description.
  await expect(page.getByRole('dialog', { name: 'About the new version' })).toHaveAccessibleDescription('Assurance Forge has been updated since this page was opened. Reload the page to use the new version.');
  expect(await sameLoad(page)).toBe(true);
  await context.unrouteAll();
  await page.getByTestId('new-version-reload').click();
  await expect.poll(() => sameLoad(page)).toBe(false);
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(notice(page)).toHaveCount(0);
});

test('found while a dialog is open, is said once it closes', async ({ page, context }) => {
  await deployed(context);
  await page.goto('/?lang=en');
  await page.getByRole('menubar').getByRole('menuitem', { name: 'Help' }).click();
  await page.getByRole('menuitem', { name: 'About Assurance Forge…' }).click();
  await expect(page.getByTestId('about')).toBeVisible();
  await returned(page, 40);
  await expect(notice(page)).toBeAttached();
  await expect(page.getByTestId('new-version-announced')).toHaveText('');
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('new-version-announced')).toHaveText('New version available');
});

test('says nothing where the site has this build', async ({ page }) => {
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  const answered = page.waitForResponse('**/version.json');
  await returned(page, 40);
  await (await answered).finished();
  await expect(notice(page)).toHaveCount(0);
});

test('Reload with a new case never saved: Cancel keeps it, Save downloads it whole, and it stays open until the user has seen it arrive', async ({ page, context }) => {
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
  // Asked before the page goes: Cancel keeps the case, saved, and Reload then goes.
  await expect(dialog).toHaveAccessibleName('Has your file arrived?');
  await expect(dialog).toHaveAccessibleDescription('Your browser saves files as downloads. Check that the download has finished, then reload the page.');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toHaveCount(0);
  await expect(notice(page)).toBeFocused();
  expect((await hook(page))?.drawn?.nodes).toBe(2);
  await expect(page.getByTestId('modified')).toHaveCount(0);
  expect(await sameLoad(page)).toBe(true);
  // Changed and saved again, then reloaded from the question.
  await page.keyboard.press('Control+z');
  await expect(page.getByTestId('modified')).toBeVisible();
  await reload(page);
  await dialog.getByRole('button', { name: 'Save', exact: true }).click();
  await page.getByTestId('reload-confirm').click();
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
  en: ' Assurance Forge has been updated: reload the page.',
  ja: 'Assurance Forge が更新されました。ページを再読み込みしてください。',
} as const;

/** Each file fetched late: which it is, what asks for it, and what is said where only the connection is at fault. */
const LATE: Array<{ name: string; file: string | RegExp; at: string; ask: (page: Page) => Promise<void>; said: (page: Page) => ReturnType<Page['locator']>; connection: string | RegExp; failed: { en: string; ja: string } }> = [
  {
    name: 'the example',
    file: '**/assets/*.xmi',
    at: '/?',
    ask: (page) => page.getByTestId('welcome').getByRole('button').first().click(),
    said: status,
    connection: 'The example could not be loaded. Check the connection and try again.',
    failed: { en: 'The example could not be loaded.', ja: '例を読み込めませんでした。' },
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
    failed: { en: 'The exporter could not be loaded.', ja: 'ファイルを書き出す部分を読み込めませんでした。' },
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
    failed: { en: 'The list of licences could not be read.', ja: 'ライセンスの一覧を読み込めませんでした。' },
  },
  {
    name: 'the changelog',
    file: '**/changelog.json',
    at: '/?',
    ask: async (page) => {
      await page.getByRole('banner').getByTestId('build').click();
    },
    said: (page) => page.getByTestId('whats-new').locator('p.datum-meta'),
    connection: 'The changelog could not be read.',
    failed: { en: 'The changelog could not be read.', ja: '更新履歴を読み込めませんでした。' },
  },
];

for (const { name, file, at, ask, said, connection, failed } of LATE) {
  for (const language of ['en', 'ja'] as const) {
    test(`${name}, gone with the build before, says the update (${language})`, async ({ page, context }) => {
      await context.route(file, (route) => route.fulfill({ status: 404, body: 'gone' }));
      await deployed(context);
      await page.goto(`${at}lang=${language}`);
      await ask(page);
      await expect(said(page)).toHaveText(failed[language] + UPDATED[language]);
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

test('a site slow to answer never hides that an export failed', async ({ page, context }) => {
  let answer = () => undefined as void;
  const answered = new Promise<void>((resolve) => (answer = resolve));
  await context.route('**/af_export_wasm*.wasm', (route) => route.abort());
  await context.route('**/version.json', async (route) => {
    await answered;
    await route.fulfill({ json: { version: '9.0.0', commit: 'f'.repeat(40), date: '2030-01-01' } });
  });
  await page.goto(`${SAMPLE}&lang=en`);
  await LATE[1]!.ask(page);
  await expect(status(page)).toHaveText(/check the connection and try again/);
  answer();
  await expect(status(page)).toHaveText(LATE[1]!.failed.en + UPDATED.en);
});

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
  await expect(status(page)).toHaveText(`日本語フォントを読み込めませんでした。${UPDATED.ja}`);
  await expect(notice(page)).toHaveText('新しいバージョンがあります');
});

test('Reload with a text that was not applied asks to close without it (S11)', async ({ page, context }) => {
  await page.goto('/?sample=modules-numbered-per-module.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.locator('.af-explorer').getByRole('treeitem', { name: /^Vehicle/ }).click();
  await page.locator('[role="treeitem"]').filter({ hasText: 'Sn1' }).first().click();
  const id = page.getByTestId('element-identifier');
  await expect(id).toHaveValue('Sn1');
  await id.fill('G3');
  await id.press('Enter');
  await expect(id).toHaveAttribute('aria-invalid', 'true');
  await mark(page);
  await deployed(context);
  await returned(page, 40);
  await reload(page);
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toHaveAccessibleName('Close without the text that was not applied?');
  // The browser asks nothing of its own.
  page.on('dialog', () => expect(true, 'the browser asked').toBe(false));
  await dialog.getByRole('button', { name: 'Close without it' }).click();
  await expect.poll(() => sameLoad(page)).toBe(false);
});
