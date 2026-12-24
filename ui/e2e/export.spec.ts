// File ▸ Export ▸ Diagram as SVG… (X1 of docs/roadmap/diagram-export.md):
// the browser downloads the diagram shown as `<case>.svg`, or every module
// in `<case>.zip`, made by the core from the geometry the canvas draws. The
// file opens on a page of its own, and draws its text with the faces it
// carries at the widths the core measured.

import { expect, test, type Browser, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';

import { toggletipSaid } from './patterns';
import { wait } from './waits';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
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
  // No sentence stands in it (X1 of the UI text plan): the button says what it makes.
  await expect(dialog.locator('p')).toHaveCount(0);
  await expect(dialog.getByTestId('export-svg-export')).toHaveText('Export');
  const file = await downloaded(page);
  expect(file.name).toBe('sacm_example_core_argument.svg');
  await expect(status(page)).toHaveText('Downloaded sacm_example_core_argument.svg.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  const svg = file.bytes.toString('utf-8');
  expect(svg).toContain('role="img"');
  expect(svg).toMatch(/<desc id="af-desc">A goal structure\. Goals: 3\. Strategies: 1\. Solutions: 2\. Marked undeveloped: 1\.<\/desc>/);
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
  // How many files, and the .zip, said by the choice and the button (X2, R12 of the UI text plan).
  await dialog.getByRole('radio', { name: 'Every module, one .zip (2 files)' }).check();
  await expect(dialog.getByTestId('export-svg-export')).toHaveText('Export every module (.zip)');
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

for (const sample of ['nested-modules-mixed.sacm.xmi', 'modular-contract.sacm.xmi']) {
  test(`every module's choice counts the files the .zip holds: ${sample}`, async ({ page }) => {
    // A module of modules adds its architecture; a contract module is a file of its own.
    await opened(page, sample);
    await exportDialog(page);
    const option = page.getByRole('dialog').getByRole('radio', { name: /^Every module, one \.zip/ });
    const label = (await option.evaluate((radio) => radio.closest('label')!.textContent!)).trim();
    const count = Number(/\((\d+) files?\)$/.exec(label)![1]);
    await option.check();
    const file = await downloaded(page);
    expect(entries(file.bytes)).toHaveLength(count);
  });
}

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
  // Why, when it is chosen (UT5): no line under its name.
  await expect(item.locator('[slot="label"]')).toHaveText('Diagram as SVG…');
  await expect(item).toHaveAccessibleDescription('Not while previewing a proposal');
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
  await expect(status(page)).toContainText('The exporter could not be loaded.');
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
  await expect.poll(async () => (await hook(page))?.revision, { timeout: wait(10_000) }).toBe(1);
  await exportDialog(page);
  expect((await downloaded(page)).name).toBe('sacm_example_core_argument.svg');
  expect(fetched).toHaveLength(1);
  // Another open, cancelled: the worker is stopped and another started.
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/safety-case-sanitized-strict.sacm.xmi');
  await page.getByTestId('opening').getByRole('button', { name: 'Cancel' }).click({ timeout: wait(6_000) });
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByTestId('open-file').setInputFiles(`../testdata/sacm/${sample}`);
  await expect.poll(async () => (await hook(page))?.drawn, { timeout: wait(10_000) }).toEqual({ nodes: 8, edges: 7 });
  await exportDialog(page);
  expect((await downloaded(page)).bytes.toString('utf-8')).toContain('@font-face');
  expect(fetched).toHaveLength(2);
});

/** The split's picture: where a node's centre is on the page. */
async function inPicture(page: Page, id: string) {
  const diagram = (await hook(page)).diagram!.diagram;
  const node = diagram.nodes.find((each) => each.id === id)!;
  const picture = page.getByTestId('export-split-picture');
  await expect(picture).toHaveAttribute('data-viewport', /scale/);
  const viewport = JSON.parse((await picture.getAttribute('data-viewport'))!) as { scale: number; offsetX: number; offsetY: number };
  const box = (await picture.boundingBox())!;
  const { x, y, width, height } = node.shape.rect;
  return { x: box.x + (x + width / 2) * viewport.scale + viewport.offsetX, y: box.y + (y + height / 2) * viewport.scale + viewport.offsetY };
}

test('X2: split at nodes picked in the list and the picture, a file for each part, the cuts kept for the next export', async ({ page, browser }, info) => {
  // G1 supported through S1 by G2, G3 and G4.
  await opened(page, 'assurance-forge-example.sacm.xmi');
  await exportDialog(page);
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByRole('radio', { name: 'One file' })).toBeChecked();
  await expect(dialog.getByTestId('export-split')).toHaveCount(0);
  // How to pick: behind a (?) by Split, which is not part of the choice's name (X6 of the UI text plan).
  const about = dialog.getByTestId('export-split-tip');
  await expect(dialog.getByRole('radiogroup', { name: 'Split', exact: true })).toBeVisible();
  await about.getByRole('button', { name: 'About splitting' }).click();
  await expect(await toggletipSaid(about)).toHaveText('Click a goal or strategy to start a part there.');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await dialog.getByRole('radio', { name: 'Split at nodes' }).check();
  // No node picked yet: one file, and the button says no more (X8, R12).
  await expect(dialog.getByTestId('export-svg-export')).toHaveText('Export');
  await expect(dialog.getByTestId('export-split').locator(':scope > p')).toHaveCount(0);
  // Named as that one file is.
  await expect(dialog.getByTestId('export-split-files').getByRole('textbox', { name: 'Name of assurance-forge-example.svg' })).toHaveCount(1);
  // Only the goals and strategies another node supports are offered.
  const nodes = dialog.getByTestId('export-split-nodes').getByRole('checkbox');
  expect(await nodes.evaluateAll((boxes) => boxes.map((box) => box.closest('label')?.textContent?.trim()))).toEqual([
    'S1 OverHazards',
    'G2 LossOfBrakingControlled',
    'G3 UnintendedBrakingControlled',
    'G4 WetStoppingDistance',
  ]);
  // G3 from the list, G2 from the picture: numbered in the argument's order.
  await dialog.getByRole('checkbox', { name: 'G3 UnintendedBrakingControlled' }).check();
  const at = await inPicture(page, 'G2');
  await page.mouse.click(at.x, at.y);
  await expect(dialog.getByRole('checkbox', { name: 'G2 LossOfBrakingControlled' })).toBeChecked();
  // A click on a node it cannot be cut at does nothing.
  const top = await inPicture(page, 'G1');
  await page.mouse.click(top.x, top.y);
  await expect(dialog.getByTestId('export-split-nodes').getByRole('checkbox', { checked: true })).toHaveCount(2);
  const files = dialog.getByTestId('export-split-files');
  await expect(files.getByRole('textbox')).toHaveCount(3);
  await expect(files.getByRole('textbox', { name: 'Name of assurance-forge-example-2.svg' })).toHaveAttribute('placeholder', 'Diagram 2');
  await files.getByRole('textbox', { name: 'Name of assurance-forge-example-2.svg' }).fill('Loss of braking');
  await expect(dialog.getByTestId('export-svg-export')).toHaveText('Export 3 files (.zip)');
  // To look at.
  await dialog.screenshot({ path: info.outputPath('split-dialog.png') });

  const file = await downloaded(page);
  expect(file.name).toBe('assurance-forge-example.zip');
  await expect(status(page)).toHaveText('Downloaded assurance-forge-example.zip.');
  const parts = entries(file.bytes);
  expect(parts.map((each) => each.name)).toEqual(['assurance-forge-example-1.svg', 'assurance-forge-example-2.svg', 'assurance-forge-example-3.svg']);
  const svgs = parts.map((each) => each.bytes.toString('utf-8'));
  // The top of the argument, G2 and G3 repeated at its bottom with the
  // decorator naming where each continues; each part with the decorator at
  // its top naming the first.
  expect(svgs[0]).toContain('<title id="af-title">BrakingAssuranceCase (Diagram 1)</title>');
  expect(svgs[0].match(/class="af-off-diagram"/g)).toHaveLength(2);
  expect(svgs[0]).toContain('>Loss of braking</text>');
  expect(svgs[0]).toContain('>Diagram 3</text>');
  expect(svgs[1]).toContain('<title id="af-title">BrakingAssuranceCase (Loss of braking)</title>');
  expect(svgs[1]).toContain('id="af-Sn1"');
  expect(svgs[0]).not.toContain('id="af-Sn1"');
  for (const svg of svgs.slice(1)) {
    expect(svg.match(/class="af-off-diagram"/g)).toHaveLength(1);
    expect(svg).toContain('>Diagram 1</text>');
  }
  for (const [index, svg] of svgs.entries()) {
    const shown = await drawn(browser, svg);
    await shown.page.screenshot({ path: info.outputPath(`split-${index + 1}.png`), fullPage: true });
    for (const face of shown.faces) expect(face).toMatch(/^AF Export (Sans|Sans JP|Mono) \d+ loaded$/);
    expect(shown.image.width).toBeGreaterThan(0);
    await shown.page.close();
  }

  // The next export, after a reload, starts from the same cuts and names.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
  await exportDialog(page);
  await expect(dialog.getByRole('radio', { name: 'Split at nodes' })).toBeChecked();
  await expect(dialog.getByRole('checkbox', { name: 'G2 LossOfBrakingControlled' })).toBeChecked();
  await expect(dialog.getByRole('checkbox', { name: 'G3 UnintendedBrakingControlled' })).toBeChecked();
  await expect(dialog.getByRole('textbox', { name: 'Name of assurance-forge-example-2.svg' })).toHaveValue('Loss of braking');
  await expect(dialog.getByTestId('export-split-dropped')).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Cancel' }).click();

  // A cut whose node is gone is dropped, and the dialog says so.
  await page.evaluate(() => {
    const key = 'assurance-forge.export-split.v1';
    const kept = JSON.parse(localStorage.getItem(key)!) as Record<string, { views: Record<string, { cuts: { node: string }[] }> }>;
    for (const each of Object.values(kept)) each.views['']!.cuts.push({ node: 'gone' });
    localStorage.setItem(key, JSON.stringify(kept));
  });
  await exportDialog(page);
  await expect(dialog.getByTestId('export-split-dropped')).toHaveText('1 split point is gone.');
  await expect(dialog.getByTestId('export-split-nodes').getByRole('checkbox', { checked: true })).toHaveCount(2);
});
