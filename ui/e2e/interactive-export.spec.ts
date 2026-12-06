// File ▸ Export ▸ Interactive Diagram… (X3 of docs/roadmap/diagram-export.md):
// the browser downloads `<case>.html`, one file with the viewer, its faces and
// the drawing as data, which is then opened from disk. Its policy holds and no
// request leaves it (DX14); the tree is walked by keyboard and details open
// (DX13); pan, zoom and fit work by buttons, pointer and wheel; light and dark
// both draw; and a link to a node selects it (DX21).

import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** File ▸ Export ▸ Interactive Diagram… in `words`, exported, the file kept in the test's output. */
async function exported(page: Page, info: TestInfo, words = { file: 'File', exportMenu: 'Export', item: 'Interactive Diagram…' }) {
  await page.getByRole('menuitem', { name: words.file, exact: true }).click();
  await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.exportMenu, exact: true }).click();
  await page.getByRole('menuitem', { name: words.item }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-page-export').click();
  const done = await download;
  const path = info.outputPath(done.suggestedFilename());
  await done.saveAs(path);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  return { name: done.suggestedFilename(), path, html: readFileSync(path, 'utf-8') };
}

interface Data {
  title: string;
  nodes: { id: string; identifier: string; name?: string; statement?: string; bounds: [number, number, number, number] }[];
  outline: { node: number; level: number; reference: boolean }[];
}

/** The page's data, read as the viewer reads it. */
function dataOf(html: string): Data {
  const start = html.indexOf('<script type="application/json" id="af-data">');
  const open = html.indexOf('>', start) + 1;
  return JSON.parse(html.slice(open, html.indexOf('</script>', open))) as Data;
}

/**
 * The file at `path` opened from disk, `hash` after it, with every request
 * it makes and every violation of its policy recorded.
 */
async function openedFromDisk(page: Page, path: string, hash = '') {
  const requests: string[] = [];
  page.on('request', (request) => requests.push(request.url()));
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as unknown as { __violations: string[] }).__violations = seen;
    document.addEventListener('securitypolicyviolation', (event) => seen.push(`${event.violatedDirective} ${event.blockedURI}`));
  });
  const url = pathToFileURL(path).href;
  await page.goto(url + hash);
  await expect(page.locator('#case [role=tree]')).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  const violations = () => page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
  // Only the page itself is fetched: its fonts are data in it.
  const outside = () => requests.filter((each) => !each.startsWith('data:') && each.split('#')[0] !== url);
  return { violations, outside };
}

const viewBox = async (page: Page) =>
  (await page.locator('#case svg').first().getAttribute('viewBox'))!.split(' ').map(Number) as [number, number, number, number];

test('Interactive Diagram… downloads one page that opens from disk, holds its policy and asks for nothing', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const drawn = (await hook(page)).diagram!.diagram.nodes.length;
  const file = await exported(page, info);
  expect(file.name).toBe('sacm_example_core_argument.html');
  await expect(page.getByTestId('status')).toHaveText('Downloaded sacm_example_core_argument.html.');

  const reader = await context.newPage();
  const { violations, outside } = await openedFromDisk(reader, file.path);
  await expect(reader.locator('#case [role=treeitem]')).toHaveCount(drawn);
  // Its faces are its own, loaded from the file.
  const faces = await reader.evaluate(() => [...document.fonts].map((face) => `${face.family.replaceAll('"', '')} ${face.status}`));
  expect(faces.length).toBeGreaterThan(0);
  for (const face of faces) expect(face).toMatch(/^AF Export (Sans|Sans JP|Mono) loaded$/);
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);

  // The policy is in force: a style or a script put in the page now is refused...
  const injected = await reader.evaluate(() => {
    const style = document.createElement('style');
    style.textContent = '#case { color: rgb(255, 0, 0) !important }';
    document.head.append(style);
    const script = document.createElement('script');
    script.textContent = 'window.__ran = true';
    document.body.append(script);
    const image = document.createElement('img');
    image.src = 'https://example.invalid/pixel.png';
    document.body.append(image);
    return { red: getComputedStyle(document.getElementById('case')!).color === 'rgb(255, 0, 0)', ran: (window as unknown as { __ran?: boolean }).__ran ?? false };
  });
  expect(injected).toEqual({ red: false, ran: false });
  // Each refused by the policy, the image's request among them (Chromium lists it as a request it then blocks).
  await expect.poll(async () => (await violations()).map((each) => each.split(' ')[0].replace(/-elem$/, '')).sort()).toEqual(['img-src', 'script-src', 'style-src']);

  // ...while a stylesheet adopted by a shadow root needs no 'unsafe-inline' (DX14, the open question for the kit).
  const adopted = await reader.evaluate(() => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync('.probe { color: rgb(1, 2, 3) }');
    const host = document.createElement('div');
    const root = host.attachShadow({ mode: 'open' });
    root.adoptedStyleSheets = [sheet];
    const probe = document.createElement('span');
    probe.className = 'probe';
    probe.textContent = 'probe';
    root.append(probe);
    document.body.append(host);
    return getComputedStyle(probe).color;
  });
  expect(adopted).toBe('rgb(1, 2, 3)');
  await reader.screenshot({ path: info.outputPath('page.png') });
});

test('the tree is walked by keyboard, details open with Enter and close with Escape', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const file = await exported(page, info);
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const focusedLabel = () => reader.evaluate(() => document.activeElement?.getAttribute('aria-label') ?? document.activeElement?.tagName);
  // One tab stop after the buttons: the first row of the tree.
  let tabs = 0;
  while ((await reader.evaluate(() => document.activeElement?.getAttribute('role'))) !== 'treeitem' && tabs < 20) {
    await reader.keyboard.press('Tab');
    tabs += 1;
  }
  const first = data.nodes[data.outline[0].node];
  expect(await focusedLabel()).toContain(first.identifier);
  const focused = reader.locator('#case [role=treeitem][tabindex="0"]');
  await expect(focused).toHaveAttribute('aria-level', '1');
  await expect(reader.locator('#case [role=treeitem][tabindex="0"]')).toHaveCount(1);
  // The ring is two CSS pixels at every zoom, the fitted drawing's too.
  expect(await reader.locator('#case .afv-ring').evaluate((ring) => getComputedStyle(ring).vectorEffect)).toBe('non-scaling-stroke');

  // Down to the second row, Up back, Right in, Left out.
  await reader.keyboard.press('ArrowDown');
  const second = data.nodes[data.outline[1].node];
  expect(await focusedLabel()).toContain(second.identifier);
  await expect(focused).toHaveAttribute('aria-level', String(data.outline[1].level));
  await reader.keyboard.press('ArrowLeft');
  expect(await focusedLabel()).toContain(first.identifier);
  await reader.keyboard.press('ArrowLeft');
  await expect(focused).toHaveAttribute('aria-expanded', 'false');
  await reader.keyboard.press('ArrowRight');
  await expect(focused).toHaveAttribute('aria-expanded', 'true');
  await reader.keyboard.press('ArrowRight');
  expect(await focusedLabel()).toContain(second.identifier);
  await reader.keyboard.press('End');
  const last = data.nodes[data.outline[data.outline.length - 1].node];
  expect(await focusedLabel()).toContain(last.identifier);
  await reader.keyboard.press('Home');

  // Enter shows the details; the link names the node; Escape closes them and keeps the focus.
  await reader.keyboard.press('ArrowDown');
  await reader.keyboard.press('Enter');
  const details = reader.locator('#case .afv-details');
  await expect(details).toBeVisible();
  await expect(details.getByRole('heading')).toContainText(second.identifier);
  if (second.statement) await expect(details).toContainText(second.statement);
  await expect(focused).toHaveAttribute('aria-selected', 'true');
  expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(second.identifier)}`);
  // The node selected is in view, clear of the details.
  const [x, y, width, height] = await viewBox(reader);
  const [bx, by, bw, bh] = second.bounds;
  expect(bx >= x && by >= y && bx + bw <= x + width && by + bh <= y + height).toBe(true);
  await reader.screenshot({ path: info.outputPath('details.png') });
  await reader.keyboard.press('Escape');
  await expect(details).toBeHidden();
  expect(await focusedLabel()).toContain(second.identifier);

  // A node folding hides is faint; clicking it unfolds to it, and the keys go on from it.
  await reader.keyboard.press('Home');
  await reader.keyboard.press('ArrowLeft');
  const secondNode = reader.locator(`#case g[data-node="${data.outline[1].node}"]`);
  await expect(secondNode).toHaveClass(/afv-faint/);
  await secondNode.click();
  await expect(secondNode).not.toHaveClass(/afv-faint/);
  await expect(reader.locator(`#case g[data-node="${data.outline[0].node}"]`)).toHaveAttribute('aria-expanded', 'true');
  await reader.keyboard.press('ArrowDown');
  expect(await focusedLabel()).toContain(data.nodes[data.outline[2].node].identifier);
});

test('pan, zoom and fit work by buttons, by dragging and by the wheel', async ({ page, context }, info) => {
  await opened(page, 'assurance-forge-example.sacm.xmi');
  const file = await exported(page, info);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const fitted = await viewBox(reader);
  const tools = reader.getByRole('group', { name: 'Diagram controls' });
  await tools.getByRole('button', { name: 'Zoom in' }).click();
  const zoomed = await viewBox(reader);
  expect(zoomed[2]).toBeCloseTo(fitted[2] / 1.25, 0);
  await tools.getByRole('button', { name: 'Pan right' }).click();
  const panned = await viewBox(reader);
  expect(panned[0]).toBeGreaterThan(zoomed[0]);
  expect(panned[2]).toBeCloseTo(zoomed[2], 1);
  await tools.getByRole('button', { name: 'Pan down' }).click();
  expect((await viewBox(reader))[1]).toBeGreaterThan(panned[1]);
  await tools.getByRole('button', { name: 'Zoom out' }).click();
  await tools.getByRole('button', { name: 'Fit to view' }).click();
  expect(await viewBox(reader)).toEqual(fitted);

  // Dragging moves the drawing with the pointer.
  const stage = reader.locator('#case .afv-stage');
  const box = (await stage.boundingBox())!;
  await reader.mouse.move(box.x + 40, box.y + 40);
  await reader.mouse.down();
  await reader.mouse.move(box.x + 140, box.y + 90, { steps: 5 });
  await reader.mouse.up();
  const dragged = await viewBox(reader);
  expect(dragged[0]).toBeLessThan(fitted[0]);
  expect(dragged[1]).toBeLessThan(fitted[1]);
  // The wheel pans; with Ctrl it zooms.
  await reader.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await reader.mouse.wheel(0, 120);
  expect((await viewBox(reader))[1]).toBeGreaterThan(dragged[1]);
  await reader.keyboard.down('Control');
  await reader.mouse.wheel(0, -200);
  await reader.keyboard.up('Control');
  expect((await viewBox(reader))[2]).toBeLessThan(dragged[2]);
  await expect(tools.locator('output')).not.toHaveText(/^Zoom 100%$/);
});

test('light and dark both draw, by the reader’s choice and by the page’s button', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const file = await exported(page, info);
  const reader = await context.newPage();
  await openedFromDisk(reader, file.path);
  const ground = () => reader.locator('#case .af-ground').evaluate((rect) => getComputedStyle(rect).fill);
  const text = () => reader.locator('#case .af-node .af-text').first().evaluate((line) => getComputedStyle(line).fill);
  await reader.emulateMedia({ colorScheme: 'light' });
  expect(await ground()).toBe('rgb(228, 233, 239)');
  expect(await text()).toBe('rgb(22, 28, 35)');
  await reader.screenshot({ path: info.outputPath('light.png') });
  await reader.emulateMedia({ colorScheme: 'dark' });
  expect(await ground()).toBe('rgb(10, 13, 18)');
  expect(await text()).toBe('rgb(238, 242, 246)');
  const dark = reader.getByRole('button', { name: 'Dark' });
  await expect(dark).toHaveAttribute('aria-pressed', 'true');
  await reader.screenshot({ path: info.outputPath('dark.png') });
  // The button sets the page's look over the reader's.
  await dark.click();
  await expect(dark).toHaveAttribute('aria-pressed', 'false');
  expect(await ground()).toBe('rgb(228, 233, 239)');
  await reader.emulateMedia({ colorScheme: 'light' });
  await dark.click();
  expect(await ground()).toBe('rgb(10, 13, 18)');
  // Printed, the controls go and the outline follows the drawing.
  await reader.emulateMedia({ media: 'print' });
  await expect(reader.getByRole('group', { name: 'Diagram controls' })).toBeHidden();
  await expect(reader.locator('#case .afv-outline')).toBeVisible();
});

test('a link to a node selects it and shows it; choosing another writes its link', async ({ page, context }, info) => {
  await opened(page, 'assurance-forge-example.sacm.xmi');
  const file = await exported(page, info);
  const data = dataOf(file.html);
  // The last row: the furthest from the top, so the view must move to it.
  const target = data.nodes[data.outline[data.outline.length - 1].node];
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1000, height: 700 });
  await reader.goto('about:blank');
  await openedFromDisk(reader, file.path, `#case.${encodeURIComponent(target.identifier)}`);
  const details = reader.locator('#case .afv-details');
  await expect(details.getByRole('heading')).toContainText(target.identifier);
  await expect(reader.locator('#case [aria-selected=true]')).toHaveCount(1);
  await expect(reader.locator('#case [aria-selected=true]')).toHaveAttribute('aria-label', new RegExp(target.identifier));
  await expect
    .poll(async () => {
      const [x, y, width, height] = await viewBox(reader);
      const [bx, by, bw, bh] = target.bounds;
      return bx >= x && by >= y && bx + bw <= x + width && by + bh <= y + height;
    })
    .toBe(true);
  // A link from the outline selects its node, and the page's address names it.
  const other = data.nodes[data.outline[0].node];
  await reader.locator('#case .afv-outline').getByRole('link', { name: new RegExp(`\\b${other.identifier}\\b`) }).first().click();
  await expect(details.getByRole('heading')).toContainText(other.identifier);
  expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(other.identifier)}`);
  // A link to no node says so.
  await reader.evaluate(() => (location.hash = '#case.NOPE'));
  await expect(reader.locator('#case [role=status]')).toHaveText('This diagram has no element NOPE.');
});

test('a case whose text holds </script>, <!--, & and U+2028 opens and shows its text exactly as written', async ({ page, context }, info) => {
  const statement = 'Ends </script> and </SCRIPT > early, <!-- opens -->, & "quotes",  line para <b>bold</b>';
  const attribute = statement.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
  const xmi = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Tricky" />
  <argumentPackage xmi:id="pkg">
    <name content="Argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1" />
      <description xmi:id="d_G1"><content><value lang="en" content="${attribute}" /></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
`;
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'tricky.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xmi) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const file = await exported(page, info);
  expect(file.name).toBe('tricky.html');
  const reader = await context.newPage();
  const { violations, outside } = await openedFromDisk(reader, file.path);
  await reader.keyboard.press('Tab');
  await reader.locator('#case [role=treeitem]').first().click();
  const shown = await reader.locator('#case .afv-details dd').evaluateAll((each) => each.map((dd) => dd.textContent));
  expect(shown).toContain(statement);
  await expect(reader.locator('#case b')).toHaveCount(0);
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);
  writeFileSync(info.outputPath('statement.txt'), statement);
});
