// The startup splash (#1110): over the window from the first paint, before
// any script of the application's has run, in the system's theme and the
// browser's language; then the core's download as it arrives, until the
// welcome page is ready under it, when it goes and the page takes over. If
// the application's script never arrives it offers a reload; if the core
// cannot be downloaded it says so, with Reload focused.

import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { wait } from './waits';

const splash = (page: Page) => page.getByTestId('startup-splash');

/** Keeps every script of the application's on its way: what a first paint shows. The page never finishes loading, so go to it with `PAINTED`. */
async function noScript(context: BrowserContext) {
  await context.route('**/assets/*.js', () => undefined);
}
const PAINTED = { waitUntil: 'commit' } as const;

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
    await page.goto('/?lang=en', PAINTED);
    await expect(splash(page)).toBeVisible();
    await expect(splash(page).getByText('Assurance Forge', { exact: true })).toBeVisible();
    // Named by its label, as the splash that takes over names it.
    await expect(splash(page).getByRole('progressbar', { name: 'Loading', exact: true })).toBeVisible();
    await expect(splash(page)).toHaveCSS('background-color', frame);
  }
  // `?theme=` chooses over the system's, as the application does.
  await page.goto('/?lang=en&theme=light', PAINTED);
  await expect(splash(page)).toHaveCSS('background-color', 'rgb(228, 230, 221)');
  // The page under it is not reachable yet.
  await expect(page.locator('#root')).toHaveAttribute('inert', '');
});

test('says it in Japanese where the browser asks for it, and offers a reload if the script never arrives', async ({ page, context }) => {
  await noScript(context);
  await page.clock.install();
  await page.goto('/?lang=ja', PAINTED);
  await expect(splash(page).getByRole('progressbar', { name: '読み込み中', exact: true })).toBeVisible();
  await expect(splash(page).getByTestId('startup-reload')).toBeHidden();
  await page.clock.runFor(15_000);
  await expect(splash(page).locator('.datum-progress-detail')).toHaveText('進んでいません。');
  await expect(splash(page).getByRole('status')).toHaveText('進んでいません。');
  await expect(splash(page).getByRole('button', { name: 'ページを再読み込み' })).toBeVisible();
});

test('keeps the theme and the language chosen, the splash in them too, unless the address asks for others (#2032)', async ({ page, context }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/');
  await expect(splash(page)).toHaveCount(0);
  const choose = async (view: string, appearance: string, which: string, choice: string) => {
    await page.getByRole('menuitem', { name: view, exact: true }).click();
    await page.getByRole('menuitem', { name: appearance }).click();
    await page.getByRole('menuitem', { name: which }).click();
    await page.getByRole('menuitemradio', { name: choice }).click();
  };
  await choose('View', 'Appearance', 'Theme', 'Dark');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await choose('View', 'Appearance', 'Language', '日本語');
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
  // Loaded again: the application is in both.
  await page.reload();
  await expect(splash(page)).toHaveCount(0);
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
  await expect(page.locator('#root [data-datum-theme="dark"]').first()).toBeAttached();
  // And so is the splash, before any script of the application's.
  await noScript(context);
  await page.goto('/', PAINTED);
  await expect(splash(page).getByRole('progressbar', { name: '読み込み中', exact: true })).toBeVisible();
  await expect(splash(page)).toHaveCSS('background-color', 'rgb(14, 17, 18)');
  await page.goto('/?lang=en&theme=light', PAINTED);
  await expect(splash(page).getByRole('progressbar', { name: 'Loading', exact: true })).toBeVisible();
  await expect(splash(page)).toHaveCSS('background-color', 'rgb(228, 230, 221)');
});

test('is painted without the application’s stylesheet, which the application waits for (#2027)', async ({ page, context }) => {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  let held = 0;
  await context.route('**/assets/index-*.css', async (route) => {
    held += 1;
    await released;
    await route.continue();
  });
  await page.goto('/?lang=en', PAINTED);
  // Painted, as the browser itself says, and not only in the document.
  await expect.poll(() => page.evaluate(() => performance.getEntriesByName('first-contentful-paint').length)).toBe(1);
  await expect(splash(page)).toHaveCSS('background-color', 'rgb(228, 230, 221)');
  await expect.poll(() => held).toBe(1);
  // index.html's own: the application, its script here and run, has drawn nothing unstyled.
  await page.waitForFunction(() => !('afEarlyCore' in window));
  await expect(page.locator('#af-splash')).toBeVisible();
  release();
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('says nothing moves only while nothing does, the application’s script here and its stylesheet not (#2027, #2028)', async ({ page, context }) => {
  await context.route('**/assets/index-*.css', () => undefined);
  const release = await heldCore(context);
  await page.clock.install();
  await page.goto('/?lang=en', PAINTED);
  // The script has run, and taken the core's worker over from the splash's.
  await page.waitForFunction(() => document.querySelector('script[data-core]') && !('afEarlyCore' in window));
  await page.clock.runFor(15_000);
  const detail = page.locator('#af-splash .datum-progress-detail');
  await expect(detail).toHaveText('No progress.');
  await expect(detail).toBeVisible();
  release();
  await expect(detail).toBeHidden();
  await expect(page.locator('#af-splash')).not.toHaveAttribute('data-stalled');
  await expect(splash(page).getByTestId('startup-reload')).toBeHidden();
});

test('starts where the browser preloads nothing, whether it says so or not (#2027)', async ({ browser, baseURL }) => {
  for (const says of [false, true]) {
    const context = await browser.newContext({ baseURL });
    await context.addInitScript((supported) => {
      DOMTokenList.prototype.supports = () => supported;
      // Ignored: neither loaded nor failed.
      const append = Node.prototype.appendChild;
      Node.prototype.appendChild = function <T extends Node>(node: T): T {
        return node instanceof HTMLLinkElement && node.rel === 'preload' ? node : (append.call(this, node) as T);
      };
    }, says);
    const page = await context.newPage();
    await page.goto('/?lang=en');
    await expect(page.getByTestId('welcome')).toBeVisible({ timeout: wait(15_000) });
    await context.close();
  }
});

test('the application’s stylesheet, not loaded, is said as a part that is missing (#2027)', async ({ page, context }) => {
  await context.route('**/assets/index-*.css', (route) => route.abort());
  await page.goto('/?lang=en');
  await expect(page.locator('#af-splash')).toHaveAttribute('data-phase', 'failed');
  await expect(failure(page).last()).toHaveText('AF-START-005');
});

test('the core is asked for before the application’s script has come, and once (#2028)', async ({ page, context }) => {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await context.route('**/assets/index-*.js', async (route) => {
    await released;
    await route.continue();
  });
  const asked: string[] = [];
  context.on('request', (request) => {
    if (/\/(wasm\.worker|af_wasm_bg)-[\w-]+\.(js|wasm)$/.test(request.url())) asked.push(request.url().replace(/^.*\/|-[\w-]+(?=\.\w+$)/g, ''));
  });
  await page.goto('/?lang=en', PAINTED);
  await expect.poll(() => asked).toEqual(['wasm.worker.js', 'af_wasm_bg.wasm']);
  await expect(page.locator('#af-splash')).toBeVisible();
  release();
  await expect(page.getByTestId('welcome')).toBeVisible();
  expect(asked).toEqual(['wasm.worker.js', 'af_wasm_bg.wasm']);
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
  await page.goto('/?lang=en', PAINTED);
  // Its script has run, and so set the timer, once its words are there.
  await expect(splash(page).getByRole('progressbar', { name: 'Loading', exact: true })).toBeVisible();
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

/** What the splash says of a start that failed: what was seen, what to do, and its code. */
const failure = (page: Page) => splash(page).getByTestId('startup-failure').locator('p');

const NETWORK = 'Check your connection and reload the page. On a company network, give the details to your IT support.';
const REPORT = 'Reload the page. If that does not help, copy the details and report the problem.';

/** Each way the core's file fails to come, and what is said of it (#1382). */
const FAILURES: Array<{ name: string; answer: Parameters<BrowserContext['route']>[1]; seen: string; next: string; code: string }> = [
  { name: 'missing', answer: (route) => route.fulfill({ status: 404, body: 'gone' }), seen: 'The server does not have a file the application needs.', next: REPORT, code: 'AF-START-001 · HTTP 404' },
  { name: 'refused', answer: (route) => route.fulfill({ status: 403, body: 'no' }), seen: 'The server or your network refused a file the application needs.', next: NETWORK, code: 'AF-START-001 · HTTP 403' },
  { name: 'not to be had now', answer: (route) => route.fulfill({ status: 503, body: 'later' }), seen: 'The server could not send a file the application needs.', next: 'Wait a few minutes, then reload the page.', code: 'AF-START-001 · HTTP 503' },
  { name: 'not answered', answer: (route) => route.abort(), seen: 'A file the application needs could not be loaded.', next: NETWORK, code: 'AF-START-002' },
  { name: 'a filter’s web page', answer: (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<h1>Blocked</h1>' }), seen: 'A web page came back in place of a file the application needs.', next: NETWORK, code: 'AF-START-004' },
  { name: 'not a core', answer: (route) => route.fulfill({ status: 200, contentType: 'application/wasm', body: 'not a core' }), seen: 'This browser could not run the application.', next: 'Update the browser, or try another one. If that does not help, copy the details and report the problem.', code: 'AF-START-006' },
];

for (const { name, answer, seen, next, code } of FAILURES) {
  test(`the core’s file ${name}: says what was seen and what to do, with Reload focused`, async ({ page, context }) => {
    await context.route('**/*.wasm', answer);
    await page.goto('/?lang=en');
    await expect(splash(page)).toHaveAttribute('data-phase', 'failed');
    await expect(failure(page)).toHaveText(['Assurance Forge did not start', seen, next, code]);
    // Said at once, as an alert.
    await expect(splash(page).getByRole('alert')).toHaveText(`Assurance Forge did not start ${seen} ${next}`);
    await expect(splash(page).getByRole('progressbar')).toHaveCount(0);
    await expect(splash(page).getByRole('button', { name: 'Reload page' })).toBeFocused();
    await expect(page.locator('#root')).toHaveAttribute('inert', '');
  });
}

test('says the site was updated only where it was, and a reload then starts it (#1382)', async ({ page, context }) => {
  await context.route('**/*.wasm', (route) => route.fulfill({ status: 404, body: 'gone' }));
  await context.route('**/version.json', (route) => route.fulfill({ json: { version: '9.0.0', commit: 'f'.repeat(40), date: '2030-01-01' } }));
  await page.goto('/?lang=en');
  await expect(failure(page).nth(1)).toHaveText('The server does not have a file the application needs.');
  await expect(failure(page).nth(2)).toHaveText('Assurance Forge has been updated since this page was opened. Reload the page.');
  await context.unrouteAll();
  await splash(page).getByRole('button', { name: 'Reload page' }).click();
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('the site’s answer coming late takes no focus and repeats no alert (#1382)', async ({ page, context }) => {
  let answer = () => undefined as void;
  const answered = new Promise<void>((resolve) => (answer = resolve));
  await context.route('**/*.wasm', (route) => route.fulfill({ status: 404, body: 'gone' }));
  await context.route('**/version.json', async (route) => {
    await answered;
    await route.fulfill({ json: { version: '9.0.0', commit: 'f'.repeat(40), date: '2030-01-01' } });
  });
  await page.goto('/?lang=en');
  const alert = splash(page).getByRole('alert');
  await expect(alert).toContainText(REPORT);
  const link = splash(page).getByRole('link', { name: /Report a problem/ });
  await link.focus();
  answer();
  await expect(failure(page).nth(2)).toHaveText(/has been updated/);
  await expect(link).toBeFocused();
  await expect(alert).toContainText(REPORT);
  await expect(splash(page).getByRole('status')).toHaveText(/^Assurance Forge has been updated/);
});

test('the worker’s script, and the application’s own, not loaded: each says a part is missing (#1382)', async ({ page, context }) => {
  await context.route('**/assets/wasm.worker*.js', (route) => route.abort());
  await page.goto('/?lang=en');
  await expect(failure(page).nth(1)).toHaveText('A part of the application could not be loaded.');
  await expect(failure(page).last()).toHaveText('AF-START-005');
  await context.unrouteAll();
  await context.route('**/assets/*.js', (route) => route.abort());
  await page.goto('/?lang=ja');
  // index.html's own splash: nothing of the application is there to say it.
  await expect(page.locator('#af-splash')).toHaveAttribute('data-phase', 'failed');
  const lines = ['Assurance Forge を起動できませんでした', 'アプリケーションの一部を読み込めませんでした。', '接続を確認し、ページを再読み込みしてください。会社のネットワークでは、このコードを IT 担当者に伝えてください。'];
  await expect(failure(page)).toHaveText([...lines, 'AF-START-005']);
  await expect(splash(page).getByRole('alert')).toHaveText(lines.join(' '));
  await expect(splash(page).getByRole('progressbar')).toHaveCount(0);
  await expect(splash(page).getByRole('button', { name: 'ページを再読み込み' })).toBeFocused();
});

test('a worker’s script that stops as it runs is not one that did not come (#1382)', async ({ page, context }) => {
  await context.route('**/assets/wasm.worker*.js', (route) => route.fulfill({ status: 200, contentType: 'text/javascript', body: 'undefined.missing;' }));
  await page.goto('/?lang=en');
  await expect(failure(page).nth(1)).toHaveText('This browser could not run the application.');
  await expect(failure(page).last()).toHaveText('AF-START-006');
});

test('a script that is not the application’s, not loaded, fails nothing (#1382)', async ({ page, context }) => {
  // The application's own on its way, as another's fails beside it.
  await noScript(context);
  await context.route('**/injected.js', (route) => route.abort());
  await page.goto('/?lang=en', PAINTED);
  const bar = splash(page).getByRole('progressbar', { name: 'Loading', exact: true });
  await expect(bar).toBeVisible();
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        const script = document.createElement('script');
        script.src = '/injected.js';
        script.addEventListener('error', () => resolve());
        document.head.append(script);
      }),
  );
  await expect(page.locator('#af-splash')).not.toHaveAttribute('data-phase', 'failed');
  await expect(bar).toBeVisible();
});

test('the details are copied, or shown to copy by hand, and hold no address but the site’s (#1382)', async ({ page, context }) => {
  await context.route('**/*.wasm', (route) => route.fulfill({ status: 404, body: 'gone' }));
  await page.addInitScript(() => {
    const kept: string[] = [];
    Object.assign(window, { kept, refuse: false });
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: (text: string) => ((window as unknown as { refuse: boolean }).refuse ? Promise.reject(new Error('no')) : Promise.resolve(void kept.push(text))) } });
  });
  await page.goto('/?lang=en&secret=token#mine');
  await splash(page).getByRole('button', { name: 'Copy details' }).click();
  await expect(splash(page).getByRole('status')).toHaveText('Details copied.');
  const text = await page.evaluate(() => (window as unknown as { kept: string[] }).kept[0]);
  expect(text).toMatch(/^Assurance Forge did not start\nCode: AF-START-001\nHTTP status: 404\nFile: [\w-]+\.wasm\n/);
  expect(text).toContain(`Site: ${new URL(page.url()).origin}\n`);
  expect(text).not.toMatch(/secret|token|mine/);
  await page.evaluate(() => Object.assign(window, { refuse: true }));
  await splash(page).getByRole('button', { name: 'Copy details' }).click();
  await expect(page.getByRole('textbox', { name: 'Not copied. Copy this text:' })).toBeFocused();
  await expect(page.getByRole('textbox', { name: 'Not copied. Copy this text:' })).toHaveValue(/^Assurance Forge did not start\nCode: AF-START-001/);
});

test('fits a window 320 px wide in either language (#1382)', async ({ page, context }) => {
  await context.route('**/*.wasm', (route) => route.abort());
  await page.setViewportSize({ width: 320, height: 640 });
  for (const lang of ['en', 'ja']) {
    await page.goto(`/?lang=${lang}`);
    await expect(splash(page)).toHaveAttribute('data-phase', 'failed');
    expect(await splash(page).evaluate((element) => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(0);
  }
});

test('late clipboard refusals keep the latest startup result and leave focus where the user moved it', async ({ context, page }) => {
  await context.route('**/*.wasm', (route) => route.fulfill({ status: 404, body: 'gone' }));
  await page.addInitScript(() => {
    const refusals: (() => void)[] = [];
    Object.assign(window, { refuseCopy: () => refusals.shift()?.() });
    let calls = 0;
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: () => ++calls === 2 ? Promise.resolve() : new Promise<void>((_, reject) => refusals.push(() => reject(new Error('denied')))),
      },
    });
  });
  const refuse = () => page.evaluate(() => (window as unknown as { refuseCopy: () => void }).refuseCopy());
  await page.goto('/?lang=en');
  const copy = splash(page).getByRole('button', { name: 'Copy details' });
  const reload = splash(page).getByRole('button', { name: 'Reload page' });
  const said = splash(page).getByRole('status');
  await copy.press('Enter');
  await copy.press('Enter');
  await expect(said).toHaveText('Details copied.');
  await refuse();
  await expect(copy).toBeFocused();
  await expect(said).toHaveText('Details copied.');
  await copy.press('Enter');
  await reload.focus();
  await refuse();
  await expect(splash(page).getByRole('textbox')).toBeVisible();
  await expect(reload).toBeFocused();
  await expect(said).toHaveText('Not copied. Copy this text:');
});
