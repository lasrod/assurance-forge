// The startup splash (#1110): over the window from the first paint, before
// any script of the application's has run, in the system's theme and the
// browser's language; then the core's download as it arrives, until the
// welcome page is ready under it, when it goes and the page takes over. If
// the application's script never arrives it offers a reload; if the core
// cannot be downloaded it says so, with Reload focused.

import { expect, test, type BrowserContext, type Page } from '@playwright/test';

const splash = (page: Page) => page.getByTestId('startup-splash');

/** Keeps every script of the application's from arriving: what a first paint shows. */
async function noScript(context: BrowserContext) {
  await context.route('**/assets/*.js', (route) => route.abort());
}

/** Holds the core's WebAssembly back until `release` is called. */
async function heldCore(context: BrowserContext): Promise<() => void> {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await context.route('**/*.wasm', async (route) => {
    await released;
    await route.continue();
  });
  return release;
}

test('is drawn before any script of the application’s runs, with its words and in the system’s theme', async ({ page, context }) => {
  await noScript(context);
  for (const [scheme, frame] of [
    ['light', 'rgb(228, 230, 221)'],
    ['dark', 'rgb(14, 17, 18)'],
  ] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await page.goto('/?lang=en');
    await expect(splash(page)).toBeVisible();
    await expect(splash(page).getByText('Assurance Forge', { exact: true })).toBeVisible();
    // Named by its label, as the splash that takes over names it.
    await expect(splash(page).getByRole('progressbar', { name: 'Loading', exact: true })).toBeVisible();
    await expect(splash(page)).toHaveCSS('background-color', frame);
  }
  // `?theme=` chooses over the system's, as the application does.
  await page.goto('/?lang=en&theme=light');
  await expect(splash(page)).toHaveCSS('background-color', 'rgb(228, 230, 221)');
  // The page under it is not reachable yet.
  await expect(page.locator('#root')).toHaveAttribute('inert', '');
});

test('says it in Japanese where the browser asks for it, and offers a reload if the script never arrives', async ({ page, context }) => {
  await noScript(context);
  await page.clock.install();
  await page.goto('/?lang=ja');
  await expect(splash(page).getByRole('progressbar', { name: '読み込み中', exact: true })).toBeVisible();
  await expect(splash(page).getByTestId('startup-reload')).toBeHidden();
  await page.clock.runFor(15_000);
  await expect(splash(page).locator('.datum-progress-detail')).toHaveText('進んでいません。');
  await expect(splash(page).getByRole('status')).toHaveText('進んでいません。');
  await expect(splash(page).getByRole('button', { name: 'ページを再読み込み' })).toBeVisible();
});

/** The label's text size and the reload button's height, as drawn. */
async function sizes(page: Page) {
  const label = await splash(page).locator('.datum-progress-label').evaluate((element) => getComputedStyle(element).fontSize);
  const box = await splash(page).getByTestId('startup-reload').boundingBox();
  return { label, button: box?.height };
}

test('keeps its sizes when the application’s splash takes over from the first paint’s', async ({ page, context }) => {
  // The first paint's, stalled, so its Reload is drawn.
  await noScript(context);
  await page.clock.install();
  await page.goto('/?lang=en');
  await page.clock.runFor(15_000);
  await expect(splash(page).getByTestId('startup-reload')).toBeVisible();
  const first = await sizes(page);
  // The application's, held at the core and stalled.
  await context.unrouteAll();
  await heldCore(context);
  await page.goto('/?lang=en');
  await expect(page.locator('#af-splash')).toHaveCount(0);
  await expect(splash(page)).toHaveCount(1);
  await page.clock.runFor(20_000);
  await expect(splash(page).getByTestId('startup-reload')).toBeVisible();
  expect(await sizes(page)).toEqual(first);
  // DATUM's page sizes, not the panels' dense ones.
  expect(first).toEqual({ label: '14px', button: 32 });
});

test('shows the download, then goes once the welcome page is ready under it', async ({ page, context }) => {
  const release = await heldCore(context);
  await page.goto('/?lang=en');
  const bar = splash(page).getByRole('progressbar', { name: 'Loading', exact: true });
  await expect(bar).toBeVisible();
  // The faces arrive while the core is held: the bar counts them.
  await expect.poll(async () => Number(await bar.getAttribute('aria-valuenow'))).toBeGreaterThan(0);
  await expect(page.getByTestId('welcome')).toBeHidden();
  release();
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(splash(page)).toHaveCount(0);
  await expect(page.locator('#root')).not.toHaveAttribute('inert');
  await expect(page.locator('#root')).not.toHaveAttribute('aria-busy');
  // Nothing of it is left to take focus or be read.
  await expect(page.locator('.af-splash')).toHaveCount(0);
});

test('says the core could not be downloaded, with Reload focused', async ({ page, context }) => {
  await context.route('**/*.wasm', (route) => route.abort());
  await page.goto('/?lang=en');
  await expect(splash(page)).toHaveAttribute('data-phase', 'failed');
  const failure = splash(page).getByTestId('startup-failure');
  await expect(failure.getByText('Assurance Forge did not start', { exact: true })).toBeVisible();
  await expect(failure.getByText('Error: the core could not be downloaded.', { exact: true })).toBeVisible();
  await expect(splash(page).getByRole('progressbar')).toHaveCount(0);
  // Said at once, as an alert.
  await expect(splash(page).getByRole('alert')).toHaveText('Assurance Forge did not start Error: the core could not be downloaded.');
  await expect(splash(page).getByRole('button', { name: 'Reload page' })).toBeFocused();
  await expect(page.locator('#root')).toHaveAttribute('inert', '');
});

test('says the core could not be downloaded when the server refuses it, as after a deploy that removed it', async ({ page, context }) => {
  await context.route('**/*.wasm', (route) => route.fulfill({ status: 404, body: 'gone' }));
  await page.goto('/?lang=en');
  await expect(splash(page)).toHaveAttribute('data-phase', 'failed');
  await expect(splash(page).getByTestId('startup-failure').getByText('Error: the core could not be downloaded.', { exact: true })).toBeVisible();
});
