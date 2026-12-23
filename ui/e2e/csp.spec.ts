// The web application's headers (#562; SD16 of docs/roadmap/security-1-0.md):
// the page runs under the CSP and the other headers the hosting sends, from
// deploy/web/_headers, with no violation: opening a case, the core's worker
// compiling its WebAssembly, the export module fetched and compiled for an
// export, and the web link dialling af-mcp on its loopback port; and isolated
// from other origins (COEP, #1203) with nothing it loads blocked. The second
// server of playwright.config.ts serves the same build as the first with
// those headers (AF_PREVIEW_HEADERS=1, ui/vite.config.ts).

import { expect, test, type Page } from '@playwright/test';
import { previewHeaders } from '../../deploy/web/site.mjs';

const HEADERS = previewHeaders();
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

// The second server's port, as playwright.config.ts gives it.
test.use({ baseURL: `http://127.0.0.1:${(Number(process.env.AF_E2E_PORT) || 4174) + 13}` });

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

/** Every CSP violation the page reports, as the browser words it or as the event says. */
function violations(page: Page): string[] {
  const seen: string[] = [];
  page.on('console', (message) => {
    if (/Content[- ]Security[- ]Policy|CSP-VIOLATION/i.test(message.text())) seen.push(message.text());
  });
  return seen;
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (event) => console.error(`CSP-VIOLATION ${event.violatedDirective} ${event.blockedURI}`));
  });
});

test('the page and its worker are served with the hosting headers', async ({ page }) => {
  const response = await page.goto(`/?sample=${SAMPLE}&lang=en`);
  const sent = response!.headers();
  for (const [name, value] of Object.entries(HEADERS)) expect(sent[name.toLowerCase()], name).toBe(value);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // The core's worker has a policy of its own, from its script's response.
  const worker = page.workers().find((each) => each.url().includes('wasm.worker'));
  expect(worker, 'the core runs in a worker').toBeTruthy();
  const script = await page.request.get(worker!.url());
  expect(script.headers()['content-security-policy']).toBe(HEADERS['Content-Security-Policy']);
  expect(script.headers()['cross-origin-embedder-policy']).toBe('require-corp');
});

test('the page is isolated from other origins, and what it loads later, the Japanese faces, is not blocked (#1203)', async ({ page }) => {
  const seen = violations(page);
  // A load COEP blocks fails as a request, with no CSP report.
  const failed: string[] = [];
  page.on('requestfailed', (request) => failed.push(`${request.url()} ${request.failure()?.errorText}`));
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // COOP with COEP: the browser isolates the page only when both hold.
  expect(await page.evaluate(() => window.crossOriginIsolated)).toBe(true);
  // View ▸ Appearance ▸ Language ▸ 日本語: the faces are fetched now (#1124, #1142).
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  const japanese = (weight: string) =>
    page.evaluate((weight) => [...document.fonts].some((face) => face.family.replaceAll('"', '') === 'DATUM Measured Sans JP' && face.weight === weight && face.status === 'loaded'), weight);
  await expect.poll(() => japanese('400')).toBe(true);
  expect(await japanese('600')).toBe(true);
  expect(failed).toEqual([]);
  expect(seen).toEqual([]);
});

test('opening a case, exporting and dialling the web link break no rule of the CSP', async ({ page }) => {
  const seen = violations(page);
  const dialled: string[] = [];
  page.on('websocket', (socket) => dialled.push(socket.url()));
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();

  // File ▸ Export ▸ Diagram as SVG…: the worker fetches the export module and compiles it.
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Diagram as SVG…' }).click();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-svg-export').click();
  expect((await download).suggestedFilename()).toMatch(/\.svg$/);

  // View ▸ Agents (MCP)…, turned on: the page dials af-mcp's port on the loopback address (WL4).
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
  await expect.poll(() => dialled[0]).toBe('ws://127.0.0.1:47613/');

  expect(seen).toEqual([]);
});

test('the welcome page with its mark, and the favicon, break no rule of the CSP (#563)', async ({ page }) => {
  const seen = violations(page);
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome').getByTestId('brand-mark')).toBeVisible();
  // Headless Chromium asks for no tab icon, so each icon the page links is
  // loaded as an image under the page's CSP: img-src, a favicon's directive.
  const links = page.locator('link[rel=icon]');
  await expect(links).toHaveCount(2);
  const widths = await page.evaluate(() =>
    Promise.all(
      Array.from(document.querySelectorAll<HTMLLinkElement>('link[rel=icon]'), (link) => {
        const image = new Image();
        return new Promise<string>((resolve) => {
          image.onload = () => resolve(`${new URL(link.href).pathname} ${image.naturalWidth > 0 ? 'drawn' : 'empty'}`);
          image.onerror = () => resolve(`${new URL(link.href).pathname} failed`);
          image.src = link.href;
        });
      }),
    ),
  );
  expect(widths.sort()).toEqual(['/favicon.ico drawn', '/favicon.svg drawn']);
  for (const [path, type] of [
    ['/favicon.svg', 'image/svg+xml'],
    ['/favicon.ico', 'image/'],
  ]) {
    const response = await page.request.get(path);
    expect(response.status(), path).toBe(200);
    expect(response.headers()['content-type'], path).toContain(type);
  }
  expect(seen).toEqual([]);
});

test('the startup splash, its stylesheet and its script, break no rule of the CSP (#1110)', async ({ page, context }) => {
  const seen = violations(page);
  // The splash as the first paint has it, before the application's script: its words are its script's.
  // Held on its way, not refused: refused, the splash says it failed (#1382).
  await context.route('**/assets/*.js', () => undefined);
  await page.goto('/?lang=en', { waitUntil: 'commit' });
  await expect(page.getByTestId('startup-splash').getByRole('progressbar', { name: 'Loading', exact: true })).toBeVisible();
  await context.unroute('**/assets/*.js');
  // Then the application's, which takes its place and goes once the welcome page is ready.
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByTestId('startup-splash')).toHaveCount(0);
  expect(seen).toEqual([]);
});

test('a connection the CSP does not allow is reported, so the check above can fail', async ({ page }) => {
  const seen = violations(page);
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.evaluate(() => {
    try {
      new WebSocket('ws://127.0.0.1:47614/');
    } catch {
      // Refused at once by the CSP, in some browsers by throwing.
    }
  });
  await expect.poll(() => seen.length).toBeGreaterThan(0);
});
