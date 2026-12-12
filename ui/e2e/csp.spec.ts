// The web application's headers (#562; SD16 of docs/roadmap/security-1-0.md):
// the page runs under the CSP and the other headers the hosting sends, from
// deploy/web/_headers, with no violation: opening a case, the core's worker
// compiling its WebAssembly, the export module fetched and compiled for an
// export, and the web link dialling af-mcp on its loopback port. The second
// server of playwright.config.ts serves the same build as the first with
// those headers (AF_PREVIEW_HEADERS=1, ui/vite.config.ts).

import { expect, test, type Page } from '@playwright/test';
import { previewHeaders } from '../../deploy/web/site.mjs';

const HEADERS = previewHeaders();
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

// The second server's port, as playwright.config.ts gives it.
test.use({ baseURL: `http://localhost:${(Number(process.env.AF_E2E_PORT) || 4174) + 13}` });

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
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
  await expect.poll(() => dialled[0]).toBe('ws://127.0.0.1:47613/');

  expect(seen).toEqual([]);
});

test('the welcome page with its mark, and the favicon, break no rule of the CSP (#563)', async ({ page }) => {
  const seen = violations(page);
  const icons: string[] = [];
  page.on('response', (response) => {
    if (/\/favicon\.(svg|ico)$/.test(response.url())) icons.push(`${new URL(response.url()).pathname} ${response.status()}`);
  });
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome').getByTestId('brand-mark')).toBeVisible();
  await expect(page.locator('link[rel=icon]')).toHaveCount(2);
  for (const [path, type] of [
    ['/favicon.svg', 'image/svg+xml'],
    ['/favicon.ico', 'image/'],
  ]) {
    const response = await page.request.get(path);
    expect(response.status(), path).toBe(200);
    expect(response.headers()['content-type'], path).toContain(type);
  }
  expect(icons.every((each) => each.endsWith(' 200')), icons.join(', ')).toBe(true);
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
