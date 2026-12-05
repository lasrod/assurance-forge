// File ▸ Export ▸ Diagram as SVG… (X1 of docs/roadmap/diagram-export.md):
// the browser downloads the diagram shown as `<case>.svg`, or every module
// in `<case>.zip`, made by the core from the geometry the canvas draws. The
// file opens on a page of its own, and draws its text with the faces it
// carries at the widths the core measured.

import { expect, test, type Browser, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** File ▸ Export ▸ Diagram as SVG…, in the interface's `words`. */
async function exportDialog(page: Page, words = { file: 'File', exportMenu: 'Export', item: 'Diagram as SVG…' }) {
  await page.getByRole('menuitem', { name: words.file, exact: true }).click();
  await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.exportMenu, exact: true }).click();
  await page.getByRole('menuitem', { name: words.item }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
}

/** Exports from the dialog open and gives what the browser downloaded. */
async function downloaded(page: Page) {
  const download = page.waitForEvent('download');
  await page.getByTestId('export-svg-export').click();
  const done = await download;
  const path = await done.path();
  return { name: done.suggestedFilename(), bytes: readFileSync(path) };
}

/** The names and bytes of a stored `.zip`, by its central directory. */
function entries(zip: Buffer): { name: string; bytes: Buffer }[] {
  const end = zip.length - 22;
  expect(zip.readUInt32LE(end)).toBe(0x06054b50);
  let at = zip.readUInt32LE(end + 16);
  const out = [];
  for (let i = 0; i < zip.readUInt16LE(end + 10); i++) {
    const size = zip.readUInt32LE(at + 24);
    const nameLength = zip.readUInt16LE(at + 28);
    const header = zip.readUInt32LE(at + 42);
    const name = zip.subarray(at + 46, at + 46 + nameLength).toString('utf-8');
    const data = header + 30 + zip.readUInt16LE(header + 26) + zip.readUInt16LE(header + 28);
    out.push({ name, bytes: zip.subarray(data, data + size) });
    at += 46 + nameLength;
  }
  return out;
}

/**
 * `svg` on a page of its own, inline, once its faces have loaded: every
 * text line's width as drawn, by node, and whether it also opens as an
 * image.
 */
async function drawn(browser: Browser, svg: string) {
  const page = await browser.newPage();
  await page.setContent(`<!doctype html><meta charset="utf-8"><body style="margin:0">${svg.replace(/^<\?xml[^>]*>\s*/, '')}</body>`);
  const result = await page.evaluate(async (text) => {
    await document.fonts.ready;
    const faces = [...document.fonts].map((face) => {
      const family = face.family.replaceAll('"', '').replaceAll("'", '');
      return `${family} ${face.weight} ${face.status}`;
    });
    const lines: Record<string, { text: string; width: number }[]> = {};
    for (const node of document.querySelectorAll<SVGGElement>('g.af-node')) {
      lines[node.id] = [...node.querySelectorAll<SVGTextElement>('text')].map((line) => ({
        text: line.textContent ?? '',
        width: line.getComputedTextLength(),
      }));
    }
    const image = new Image();
    image.src = URL.createObjectURL(new Blob([text], { type: 'image/svg+xml' }));
    await image.decode();
    return { faces, lines, image: { width: image.naturalWidth, height: image.naturalHeight } };
  }, svg);
  return { page, ...result };
}

/** Every text line of the canvas's diagram is in the file at the width the core measured, drawn with the faces it carries. */
async function sameAsTheCanvas(app: Page, browser: Browser, svg: string) {
  const diagram = (await hook(app)).diagram!.diagram;
  const shown = await drawn(browser, svg);
  expect(shown.faces.length).toBeGreaterThan(0);
  for (const face of shown.faces) expect(face).toMatch(/^AF Export (Sans|Sans JP|Mono) \d+ loaded$/);
  expect(shown.image.width).toBeGreaterThan(0);
  let compared = 0;
  for (const node of diagram.nodes) {
    const lines = shown.lines[`af-${node.id}`];
    expect(lines, node.id).toBeDefined();
    for (const line of node.text) {
      const found = lines.find((each) => each.text === line.text);
      expect(found, `${node.id}: ${line.text}`).toBeDefined();
      expect(Math.abs(found!.width - line.width), `${node.id}: ${line.text}`).toBeLessThan(0.75);
      compared += 1;
    }
  }
  expect(compared).toBeGreaterThan(0);
  return shown.page;
}

test('Diagram as SVG… downloads the diagram shown, which opens and draws its text as the canvas does', async ({ page, browser }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await exportDialog(page);
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByRole('radio', { name: 'The diagram shown: the whole case' })).toBeChecked();
  await expect(dialog.getByRole('radio', { name: 'Light' })).toBeChecked();
  const file = await downloaded(page);
  expect(file.name).toBe('sacm_example_core_argument.svg');
  await expect(status(page)).toHaveText('Downloaded sacm_example_core_argument.svg.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  const svg = file.bytes.toString('utf-8');
  expect(svg).toContain('role="img"');
  expect(svg).toMatch(/<desc id="af-desc">A goal structure\. Goals: 3\. Strategies: 1\. Solutions: 2\. Undeveloped goals: 1\.<\/desc>/);
  const shown = await sameAsTheCanvas(page, browser, svg);
  // To look at beside the canvas.
  await shown.screenshot({ path: info.outputPath('export.png'), fullPage: true });
  await page.screenshot({ path: info.outputPath('canvas.png') });
  await shown.close();
});

test('every module is a file of its own in one .zip, and dark is chosen in the dialog', async ({ page, browser }) => {
  await opened(page, 'modular.sacm.xmi');
  await exportDialog(page);
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('radio', { name: 'Every module, a file each (2)' }).check();
  await expect(dialog.getByTestId('export-svg-zip')).toBeVisible();
  await dialog.getByRole('radio', { name: 'Dark' }).check();
  const file = await downloaded(page);
  expect(file.name).toBe('modular.zip');
  const files = entries(file.bytes);
  expect(files.map((each) => each.name)).toEqual(['Vehicle.svg', 'Braking.svg']);
  for (const each of files) {
    const svg = each.bytes.toString('utf-8');
    expect(svg).toContain(`<title id="af-title">VehicleAssuranceCase: ${each.name.replace('.svg', '')}</title>`);
    // The dark ground.
    expect(svg).toContain('#0a0d12');
    const shown = await drawn(browser, svg);
    expect(Object.keys(shown.lines).length).toBeGreaterThan(0);
    expect(shown.image.width).toBeGreaterThan(0);
    await shown.page.close();
  }
});

test('in Japanese, the menu and the file are in Japanese and the faces carry its characters', async ({ page, browser }) => {
  await opened(page, 'gallery-japanese.sacm.xmi', 'ja');
  await exportDialog(page, { file: 'ファイル', exportMenu: '書き出し', item: 'ダイアグラムを SVG で…' });
  await expect(page.getByRole('dialog').getByRole('radio', { name: '表示中のダイアグラム：ケース全体' })).toBeChecked();
  const file = await downloaded(page);
  expect(file.name).toBe('gallery-japanese.svg');
  await expect(status(page)).toHaveText('gallery-japanese.svg をダウンロードしました。');
  const svg = file.bytes.toString('utf-8');
  expect(svg).toContain(' lang="ja"');
  expect(svg).toContain('ゴール構造。');
  // The notice of the faces in the interface's words; their licence as written.
  expect(svg).toContain('で作成。このファイルのフォント AF Export Sans、AF Export Sans JP、AF Export Mono は');
  expect(svg).toContain('SIL Open Font License');
  const shown = await sameAsTheCanvas(page, browser, svg);
  await shown.close();
});

test('while a proposal is shown, the export says to close it first', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  // A proposal started on a node.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  const item = page.getByRole('menuitem', { name: /^Diagram as SVG…/ });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toContainText('Close the proposal shown first');
});

test('the export module is fetched on the first export, not before and not again', async ({ page }) => {
  // The faces' packing is a module of its own (DX3): the application
  // starts and works without it, and the first export fetches it.
  const fetched: string[] = [];
  page.context().on('request', (request) => {
    if (request.url().includes('af_export_wasm')) fetched.push(request.url());
  });
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await expect(page.getByTestId('element-properties')).toBeVisible();
  expect(fetched).toEqual([]);
  await exportDialog(page);
  expect((await downloaded(page)).name).toBe('sacm_example_core_argument.svg');
  expect(fetched.filter((url) => url.endsWith('.wasm'))).toHaveLength(1);
  const first = fetched.length;
  await exportDialog(page);
  await page.getByRole('dialog').getByRole('radio', { name: 'Dark' }).check();
  expect((await downloaded(page)).bytes.toString('utf-8')).toContain('@font-face');
  expect(fetched).toHaveLength(first);
});

test('an export whose module did not load says so, and the next export loads it', async ({ page }) => {
  let refused = 0;
  await page.context().route(
    (url) => url.pathname.includes('af_export_wasm'),
    async (route) => {
      if (refused++ === 0) await route.abort('internetdisconnected');
      else await route.continue();
    },
  );
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await exportDialog(page);
  await page.getByTestId('export-svg-export').click();
  await expect(status(page)).toContainText('The part of Assurance Forge that makes the file could not be loaded.');
  await exportDialog(page);
  expect((await downloaded(page)).name).toBe('sacm_example_core_argument.svg');
  expect(refused).toBe(2);
});

test('after Cancel restarts the core, the next export loads the module again in the new worker', async ({ page }) => {
  // Cancel stops the worker and starts another (P7): the export module
  // lived in the stopped one, so the new one fetches its own.
  const fetched: string[] = [];
  page.context().on('request', (request) => {
    if (request.url().includes('af_export_wasm')) fetched.push(request.url());
  });
  const sample = 'sacm_example_core_argument.sacm.xmi';
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&slowOpen=1200`);
  await expect.poll(async () => (await hook(page))?.revision, { timeout: 10_000 }).toBe(1);
  await exportDialog(page);
  expect((await downloaded(page)).name).toBe('sacm_example_core_argument.svg');
  expect(fetched).toHaveLength(1);
  // Another open, cancelled: the worker is stopped and another started.
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/safety-case-sanitized-strict.sacm.xmi');
  await page.getByTestId('opening').getByRole('button', { name: 'Cancel' }).click({ timeout: 6_000 });
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByTestId('open-file').setInputFiles(`../testdata/sacm/${sample}`);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: 10_000 }).toEqual({ nodes: 8, edges: 7 });
  await exportDialog(page);
  expect((await downloaded(page)).bytes.toString('utf-8')).toContain('@font-face');
  expect(fetched).toHaveLength(2);
});
