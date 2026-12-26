// File ▸ Export ▸ Interactive Diagram… (X3 of docs/roadmap/diagram-export.md):
// the browser downloads `<case>.html`, one file with the viewer, its faces and
// the drawing as data, which is then opened from disk. Its policy holds and no
// request leaves it (DX14); the Argument Navigator is walked by keyboard,
// shares the selection with the drawing and details open (DX13); pan, zoom and
// fit work by buttons, pointer, wheel and keys; light and dark both draw; and a
// link to a node selects it (DX21).

import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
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
  // What the file is and holds, said once it is written (X10, X11 of the UI text plan).
  await expect(page.getByTestId('status')).toHaveText("Downloaded sacm_example_core_argument.html: it opens in any browser. It holds every element's text.");

  const reader = await context.newPage();
  const { violations, outside } = await openedFromDisk(reader, file.path);
  await expect(reader.locator('#case .afv-stage g[data-node]')).toHaveCount(drawn);
  // The Argument Navigator lists every row of the outline, a reference among them (SP8).
  await expect(reader.locator('#case [role=tree] [role=treeitem]')).toHaveCount(dataOf(file.html).outline.length);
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

test('the Argument Navigator is walked by keyboard, details open with Enter and close with Escape', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const file = await exported(page, info);
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const navigator = reader.getByRole('navigation', { name: 'Argument Navigator' });
  await expect(navigator.getByRole('tree', { name: 'Argument Navigator' })).toBeVisible();
  const focusedRow = () => reader.evaluate(() => document.activeElement?.getAttribute('data-row'));
  // One tab stop for the tree: its first row.
  let tabs = 0;
  while ((await reader.evaluate(() => document.activeElement?.getAttribute('role'))) !== 'treeitem' && tabs < 30) {
    await reader.keyboard.press('Tab');
    tabs += 1;
  }
  expect(await focusedRow()).toBe('0');
  const focused = reader.locator('#case [role=treeitem][tabindex="0"]');
  await expect(focused).toHaveCount(1);
  await expect(focused).toHaveAttribute('aria-level', '1');
  const first = data.nodes[data.outline[0].node];
  await expect(focused.locator('.afv-row-meta')).toHaveText(first.identifier);
  // The row says its node's name, not its statement, as the app's Navigator does.
  if (first.name && first.name !== first.identifier) await expect(focused.locator('.afv-row-label')).toContainText(first.name);
  if (first.statement && first.name) await expect(focused).not.toContainText(first.statement);
  // While the tree has the focus, its row's node is ringed in the drawing: two CSS pixels at every zoom.
  await expect(reader.locator('#case .afv-ring')).toBeVisible();
  expect(await reader.locator('#case .afv-ring').evaluate((ring) => getComputedStyle(ring).vectorEffect)).toBe('non-scaling-stroke');
  // The focus is seen: two pixels, in the text's colour.
  expect(await focused.evaluate((row) => [getComputedStyle(row).outlineStyle, getComputedStyle(row).outlineWidth])).toEqual(['solid', '2px']);

  // Down to the second row, Left to its parent, Left collapses, Right expands, Right in.
  await reader.keyboard.press('ArrowDown');
  expect(await focusedRow()).toBe('1');
  await expect(focused).toHaveAttribute('aria-level', String(data.outline[1].level));
  await reader.keyboard.press('ArrowLeft');
  expect(await focusedRow()).toBe('0');
  await reader.keyboard.press('ArrowLeft');
  await expect(focused).toHaveAttribute('aria-expanded', 'false');
  const second = reader.locator('#case [role=treeitem][data-row="1"]');
  await expect(second).toBeHidden();
  // Collapsing fades nothing in the drawing.
  expect(await reader.locator('#case .afv-stage g[data-node]').evaluateAll((all) => all.filter((each) => getComputedStyle(each).opacity !== '1').length)).toBe(0);
  await reader.keyboard.press('ArrowRight');
  await expect(focused).toHaveAttribute('aria-expanded', 'true');
  await expect(second).toBeVisible();
  await reader.keyboard.press('ArrowRight');
  expect(await focusedRow()).toBe('1');
  await reader.keyboard.press('End');
  expect(await focusedRow()).toBe(String(data.outline.length - 1));
  await reader.keyboard.press('Home');
  expect(await focusedRow()).toBe('0');

  // Enter shows the details and selects the row; the link names the node; Escape closes them and keeps the focus.
  await reader.keyboard.press('ArrowDown');
  await reader.keyboard.press('Enter');
  const details = reader.locator('#case .afv-details');
  const node = data.nodes[data.outline[1].node];
  await expect(details).toBeVisible();
  await expect(details.getByRole('heading')).toContainText(node.identifier);
  if (node.statement) await expect(details).toContainText(node.statement);
  await expect(second).toHaveAttribute('aria-selected', 'true');
  await expect(reader.locator('#case [aria-selected=true]')).toHaveCount(1);
  expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(node.identifier)}`);
  // The node selected is in view, clear of the details.
  const [x, y, width, height] = await viewBox(reader);
  const [bx, by, bw, bh] = node.bounds;
  expect(bx >= x && by >= y && bx + bw <= x + width && by + bh <= y + height).toBe(true);
  await reader.screenshot({ path: info.outputPath('navigator-keyboard.png') });
  await reader.keyboard.press('Escape');
  await expect(details).toBeHidden();
  expect(await focusedRow()).toBe('1');
  // Space selects too.
  await reader.keyboard.press('Space');
  await expect(details).toBeVisible();
});

test('the Argument Navigator and the drawing share the selection, and a link opens the rows above its node', async ({ page, context }, info) => {
  await opened(page, 'assurance-forge-example.sacm.xmi');
  const file = await exported(page, info);
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const row = (index: number) => reader.locator(`#case [role=treeitem][data-row="${index}"]`);
  const chevron = (index: number) => row(index).locator('.afv-row-toggle');
  const ownRow = (node: number) => data.outline.findIndex((each) => each.node === node && !each.reference);
  // Every branch starts expanded, as the app's do.
  const branches = await reader.locator('#case [role=treeitem][aria-expanded]').count();
  expect(branches).toBeGreaterThan(0);
  await expect(reader.locator('#case [role=treeitem][aria-expanded=false]')).toHaveCount(0);

  // The chevron collapses and expands its row, and selects nothing.
  await chevron(0).click();
  await expect(row(0)).toHaveAttribute('aria-expanded', 'false');
  await expect(row(1)).toBeHidden();
  await expect(reader.locator('#case [aria-selected=true]')).toHaveCount(0);
  await expect(reader.locator('#case .afv-details')).toBeHidden();
  await chevron(0).click();
  await expect(row(0)).toHaveAttribute('aria-expanded', 'true');
  await expect(row(1)).toBeVisible();

  // From the drawing to the Navigator: a node clicked under a collapsed row selects its own row, opens the
  // rows above it and scrolls it into view.
  // The last row of its own under the first root, as deep as the first root's rows go.
  let end = 1;
  while (end < data.outline.length && data.outline[end].level > 1) end += 1;
  let deep = end - 1;
  while (deep > 1 && data.outline[deep].reference) deep -= 1;
  expect(data.outline[deep].level).toBeGreaterThan(1);
  const deepNode = data.outline[deep].node;
  await chevron(0).click();
  await expect(row(deep)).toBeHidden();
  const drawn = reader.locator(`#case .afv-stage g[data-node="${deepNode}"]`);
  await reader.getByRole('button', { name: 'Fit to view' }).click();
  const box = (await drawn.boundingBox())!;
  await reader.mouse.click(box.x + 8, box.y + 6);
  await expect(row(deep)).toBeVisible();
  await expect(row(deep)).toHaveAttribute('aria-selected', 'true');
  await expect(row(0)).toHaveAttribute('aria-expanded', 'true');
  const inPane = async (index: number) => {
    const pane = (await reader.locator('#case .afv-navigator').boundingBox())!;
    const shown = (await row(index).boundingBox())!;
    return shown.y >= pane.y - 1 && shown.y + shown.height <= pane.y + pane.height + 1;
  };
  await expect.poll(() => inPane(deep)).toBe(true);
  await reader.screenshot({ path: info.outputPath('navigator-from-drawing.png') });

  // From the Navigator to the drawing: a row clicked selects its node, marks it and moves it into view.
  const top = data.nodes[data.outline[0].node];
  await row(0).click();
  await expect(row(0)).toHaveAttribute('aria-selected', 'true');
  await expect(row(deep)).toHaveAttribute('aria-selected', 'false');
  await expect(reader.locator('#case .afv-details').getByRole('heading')).toContainText(top.identifier);
  // Its outline doubled (#1391): the outline again, and a line inside it.
  const mark = reader.locator('#case .afv-selection');
  await expect(mark).toHaveCount(2);
  await expect(mark.first()).toBeVisible();
  const [outer, inner] = await mark.evaluateAll((marks) =>
    marks.map((each) => {
      const { x, y, width, height } = (each as SVGGraphicsElement).getBBox();
      return { x, y, width, height };
    }),
  );
  expect(inner.x).toBeGreaterThan(outer.x);
  expect(inner.y).toBeGreaterThan(outer.y);
  expect(inner.x + inner.width).toBeLessThan(outer.x + outer.width);
  expect(outer.x).toBeGreaterThanOrEqual(top.bounds[0] - 0.01);
  expect(outer.y).toBeGreaterThanOrEqual(top.bounds[1] - 0.01);
  await expect
    .poll(async () => {
      const [x, y, width, height] = await viewBox(reader);
      const [bx, by, bw, bh] = top.bounds;
      return bx >= x && by >= y && bx + bw <= x + width && by + bh <= y + height;
    })
    .toBe(true);

  // A link to a node whose rows are collapsed opens them and selects its row (DX21).
  await chevron(0).click();
  await expect(row(deep)).toBeHidden();
  const target = data.nodes[deepNode];
  await reader.evaluate((hash) => (location.hash = hash), `#case.${encodeURIComponent(target.identifier)}`);
  await expect(row(deep)).toBeVisible();
  await expect(row(deep)).toHaveAttribute('aria-selected', 'true');
  await expect.poll(() => inPane(deep)).toBe(true);
  expect(ownRow(deepNode)).toBe(deep);

  // The drawing is a region of its own whose arrows pan and whose + zooms.
  const stage = reader.getByRole('region', { name: 'Diagram', exact: true });
  await expect(stage).toHaveAccessibleDescription(new RegExp(`^${data.title} `));
  await stage.focus();
  const before = await viewBox(reader);
  await reader.keyboard.press('ArrowRight');
  expect((await viewBox(reader))[0]).toBeGreaterThan(before[0]);
  await reader.keyboard.press('+');
  expect((await viewBox(reader))[2]).toBeLessThan(before[2]);

  // Printed, every row shows, the collapsed ones too, after the drawing.
  await chevron(0).click();
  await expect(row(1)).toBeHidden();
  await reader.emulateMedia({ media: 'print' });
  for (const index of [1, deep]) await expect(row(index)).toBeVisible();
  const visible = await reader.locator('#case [role=treeitem]').evaluateAll((all) => all.filter((each) => (each as HTMLElement).offsetParent !== null).length);
  expect(visible).toBe(data.outline.length);
  const drawing = (await reader.locator('#case .afv-stage').boundingBox())!;
  const navigatorBox = (await reader.locator('#case .afv-navigator').boundingBox())!;
  expect(navigatorBox.y).toBeGreaterThanOrEqual(drawing.y + drawing.height - 1);
  await reader.emulateMedia({ media: 'screen' });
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
  // With Ctrl the wheel zooms; the wheel alone is the next test's.
  await reader.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await reader.keyboard.down('Control');
  // A pinch's step, not a notch: a notch's 1.65 takes this view to 100%, which the check below cannot tell from no zoom.
  await reader.mouse.wheel(0, -40);
  await reader.keyboard.up('Control');
  expect((await viewBox(reader))[2]).toBeLessThan(dragged[2]);
  await expect(tools.locator('output')).not.toHaveText(/^Zoom 100%$/);
});

test('a mouse’s wheel zooms about the pointer, a touchpad’s scroll pans, and Shift and the wheel pan sideways, as on the canvas (#1318)', async ({ page, context }, info) => {
  await opened(page, 'assurance-forge-example.sacm.xmi');
  const file = await exported(page, info);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const drawing = (await reader.locator('#case svg').first().boundingBox())!;
  const pointer = { x: drawing.x + drawing.width * 0.3, y: drawing.y + drawing.height * 0.4 };
  /** The drawing's point under the pointer, and the drawing's units in a CSS pixel. */
  const under = async () => {
    const [x, y, width] = await viewBox(reader);
    const unit = width / drawing.width;
    return { x: x + (pointer.x - drawing.x) * unit, y: y + (pointer.y - drawing.y) * unit, unit };
  };
  await reader.mouse.move(pointer.x, pointer.y);

  // A notch of a mouse's wheel in Chromium: 100 px on the vertical axis alone. It zooms in about the pointer.
  const fitted = await viewBox(reader);
  const before = await under();
  await reader.mouse.wheel(0, -100);
  await expect.poll(async () => (await viewBox(reader))[2]).toBeCloseTo(fitted[2] / Math.exp(0.5), 1);
  const zoomed = await under();
  expect(zoomed.x).toBeCloseTo(before.x, 0);
  expect(zoomed.y).toBeCloseTo(before.y, 0);

  // A touchpad's scroll: small steps, on both axes or on one, pan. Apart from the notch by more than one gesture's gap.
  await reader.waitForTimeout(300);
  const panned = await viewBox(reader);
  await reader.mouse.wheel(12, 30);
  await reader.mouse.wheel(0, 20);
  await expect.poll(async () => (await viewBox(reader))[1]).toBeCloseTo(panned[1] + 50 * zoomed.unit, 0);
  expect((await viewBox(reader))[0]).toBeCloseTo(panned[0] + 12 * zoomed.unit, 0);
  expect((await viewBox(reader))[2]).toBe(panned[2]);

  // Shift and a mouse's wheel pan sideways, without a drag.
  await reader.waitForTimeout(300);
  const sideways = await viewBox(reader);
  await reader.keyboard.down('Shift');
  await reader.mouse.wheel(0, 100);
  await reader.keyboard.up('Shift');
  await expect.poll(async () => (await viewBox(reader))[0]).toBeCloseTo(sideways[0] + 100 * zoomed.unit, 0);
  expect((await viewBox(reader))[1]).toBe(sideways[1]);
  expect((await viewBox(reader))[2]).toBe(sideways[2]);
});

test('light and dark both draw, by the reader’s choice and by the page’s button', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const file = await exported(page, info);
  const reader = await context.newPage();
  await openedFromDisk(reader, file.path);
  const ground = () => reader.locator('#case .afv-stage .af-ground').evaluate((rect) => getComputedStyle(rect).fill);
  const text = () => reader.locator('#case .afv-stage .af-node .af-text').first().evaluate((line) => getComputedStyle(line).fill);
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
  // Printed, the controls go and the Argument Navigator follows the drawing.
  await reader.emulateMedia({ media: 'print' });
  await expect(reader.getByRole('group', { name: 'Diagram controls' })).toBeHidden();
  await expect(reader.locator('#case .afv-navigator')).toBeVisible();
});

test('the Legend lists the symbols the page draws, each drawn as the diagram draws it, hidden until its button is pressed (#1320)', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const file = await exported(page, info);
  const reader = await context.newPage();
  const { violations } = await openedFromDisk(reader, file.path);
  const legend = reader.getByRole('region', { name: 'Legend' });
  const toggle = reader.getByRole('button', { name: 'Legend' });
  // Off at first, as the app's Legend panel is.
  await expect(toggle).toHaveAttribute('aria-pressed', 'false');
  await expect(legend).toBeHidden();
  await toggle.click();
  await expect(toggle).toHaveAttribute('aria-pressed', 'true');
  await expect(legend).toBeVisible();
  // The symbols this case draws, in the legend's order, under their groups.
  const symbols = await legend.locator('.afv-legend-entry').evaluateAll((all) => all.map((each) => (each as HTMLElement).dataset.symbol));
  expect(symbols).toEqual(['goal', 'strategy', 'solution', 'context', 'assumption', 'supportedBy', 'inContextOf', 'undeveloped']);
  await expect(legend.getByRole('heading')).toHaveText(['Legend', 'Elements', 'Relationships', 'Decorators']);
  const goal = legend.locator('.afv-legend-entry[data-symbol="goal"]');
  await expect(goal).toContainText('Goal');
  await expect(goal).toContainText('A claim the argument shows to be true.');
  // Each symbol is the drawing's own, not read out: its words say it.
  await expect(goal.locator('svg.af-legend-drawing .af-shape')).toHaveCount(1);
  await expect(goal.locator('svg')).toHaveAttribute('aria-hidden', 'true');
  // No id in the page is held twice.
  const ids = await reader.evaluate(() => [...document.querySelectorAll('[id]')].map((each) => each.id));
  expect(new Set(ids).size).toBe(ids.length);
  expect(await violations()).toEqual([]);
  await reader.screenshot({ path: info.outputPath('legend.png') });
  await toggle.click();
  await expect(legend).toBeHidden();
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
  await expect(reader.locator('#case [aria-selected=true] .afv-row-meta')).toHaveText(target.identifier);
  await expect
    .poll(async () => {
      const [x, y, width, height] = await viewBox(reader);
      const [bx, by, bw, bh] = target.bounds;
      return bx >= x && by >= y && bx + bw <= x + width && by + bh <= y + height;
    })
    .toBe(true);
  // A row of the Argument Navigator selects its node, and the page's address names it.
  const other = data.nodes[data.outline[0].node];
  await reader.locator('#case [role=treeitem][data-row="0"]').click();
  await expect(details.getByRole('heading')).toContainText(other.identifier);
  expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(other.identifier)}`);
  // A link to no node says so.
  await reader.evaluate(() => (location.hash = '#case.NOPE'));
  await expect(reader.locator('#case [role=status]')).toHaveText('This diagram has no element NOPE.');
});

test('a case whose text holds </script>, <!--, & and U+2028 opens and shows its text exactly as written', async ({ page, context }, info) => {
  const statement = 'Ends </script> and </SCRIPT > early, <!-- opens -->, & "quotes", \u2028line\u2029para <b>bold</b>';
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

test('each text of the case says its own language on the page exported (#1190)', async ({ page, context }, info) => {
  const xmi = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="de" content="Fahrzeug" />
  <terminologyPackage xmi:id="tp"><name content="Glossary" />
    <terminologyElement xmi:type="sacm:Term" xmi:id="t1" value="ODD"><name lang="de" content="Einsatzbereich" /><description xmi:id="dt1"><content><value lang="ja" content="設計条件" /></content></description></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="pkg">
    <name content="Argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="de" content="Bremsen sicher" />
      <description xmi:id="d_G1"><content><value lang="en" content="Safe in its ODD." /></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
`;
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'sprachen.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xmi) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const file = await exported(page, info);
  const reader = await context.newPage();
  await openedFromDisk(reader, file.path);
  await reader.locator('#case [role=treeitem]').first().click();
  const lang = (within: string, text: string) => reader.locator(within).getByText(text, { exact: true }).evaluateAll((each) => each.map((element) => element.getAttribute('lang')));
  expect(await lang('#case .afv-title', 'Fahrzeug')).toEqual(['de']);
  expect(await lang('#case [role=tree]', 'Bremsen sicher')).toEqual(['de']);
  expect(await lang('#case .afv-details', 'Bremsen sicher')).toEqual(['de']);
  expect(await lang('#case .afv-glossary', 'Einsatzbereich')).toEqual(['de']);
  expect(await lang('#case .afv-glossary', '設計条件')).toEqual(['ja']);
  await expect(reader.locator('#case .afv-description')).toHaveAttribute('lang', 'en');
  // The row is named as before, its kind first.
  await expect(reader.locator('#case [role=treeitem]').first()).toHaveAccessibleName(/Goal.*Bremsen sicher/);
});

test('a Japanese name is drawn in one face whatever its language, not one the browser picks by lang (#1190)', async ({ page, context, browserName }, info) => {
  test.skip(browserName !== 'chromium', 'only Chromium says which faces drew a text');
  // Names tagged English (W16), untagged (marked English, as read: #1307) and tagged Japanese; the page's faces hold the characters drawn in each weight, so the names, drawn semibold, are not in its regular one.
  const claim = (id: string, lang: string, name: string) =>
    `<argumentElement xmi:type="sacm:Claim" xmi:id="${id}"><name${lang} content="${name}" /><description xmi:id="d_${id}"><content><value lang="ja" content="車両は安全である。" /></content></description></argumentElement>`;
  const names = ['直進時の骨格強度', '誤認識の低減', '運行設計領域'];
  const xmi = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case" />
  <argumentPackage xmi:id="pkg"><name content="Argument" />
    ${claim('G1', ' lang="en"', names[0])}${claim('G2', '', names[1])}${claim('G3', ' lang="ja"', names[2])}
  </argumentPackage>
</sacm:AssuranceCasePackage>
`;
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'namen.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xmi) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const file = await exported(page, info);
  const reader = await context.newPage();
  await openedFromDisk(reader, file.path);
  const tree = reader.locator('#case [role=tree]');
  expect(await Promise.all(names.map((name) => tree.getByText(name, { exact: true }).getAttribute('lang')))).toEqual(['en', 'en', 'ja']);
  // A Japanese family of the reader's, by a face the test brings: which are installed differs from machine to machine.
  const face = readFileSync(new URL('../node_modules/@assurance-forge/datum-fonts/dist/measured/IBMPlexSansJP-Regular.ttf', import.meta.url)).toString('base64');
  await reader.evaluate(async (base64) => {
    const bytes = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
    document.fonts.add(await new FontFace('Hiragino Sans', bytes).load());
  }, face);
  const client = await context.newCDPSession(reader);
  await client.send('DOM.enable');
  await client.send('CSS.enable');
  const { root } = await client.send('DOM.getDocument');
  const drawn = async (name: string) => {
    const mark = `face-${names.indexOf(name)}`;
    await tree.getByText(name, { exact: true }).evaluate((element, id) => element.setAttribute('data-test-face', id), mark);
    const { nodeId } = await client.send('DOM.querySelector', { nodeId: root.nodeId, selector: `[data-test-face="${mark}"]` });
    const { fonts } = await client.send('CSS.getPlatformFontsForNode', { nodeId });
    return fonts.map((font) => `${font.familyName}${font.isCustomFont ? '' : ', installed'}: ${font.glyphCount}`);
  };
  for (const name of names) await expect.poll(() => drawn(name), name).toEqual([`IBM Plex Sans JP: ${name.length}`]);
});

test("a selected choice has a second line outside it, open short of its label at every zoom, as the canvas draws it (#1391, #1425)", async ({ page, context }, info) => {
  // The pattern with a choice, opened as a case.
  const text = readFileSync('../testdata/sacm/pattern-choice.sacm.xmi', 'utf8').replace(' isAbstract="true"', '');
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'pattern-choice.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const file = await exported(page, info);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  await openedFromDisk(reader, file.path);
  const choice = reader.locator('#case [data-node]').filter({ has: reader.locator('.af-choice') }).first();
  await choice.locator('.af-choice').click();
  // Its outline, then the second line outside it.
  const lines = reader.locator('#case .afv-selection');
  await expect(lines).toHaveCount(2);
  const ring = lines.last();
  await expect(reader.locator('#case .afv-selection-heavy')).toHaveCount(0);
  const label = Number(await choice.locator('text.af-meta').getAttribute('x'));
  expect(Number.isFinite(label)).toBe(true);
  /** The furthest right the ring's middle goes, and how many CSS px one unit of the drawing is. */
  const reach = () =>
    ring.evaluate((element) => {
      const svg = (element as SVGGraphicsElement).ownerSVGElement!;
      const box = (element as SVGGraphicsElement).getBBox();
      return { right: box.x + box.width, scale: svg.getScreenCTM()!.a };
    });
  // Zoomed out until the ring would reach the label, it stops 2px of ground and half its 1px short of it.
  const tools = reader.getByRole('group', { name: 'Diagram controls' });
  for (let step = 0; step < 8; step += 1) {
    await tools.getByRole('button', { name: 'Zoom out' }).click();
    const { right, scale } = await reach();
    expect(right, `step ${step}, zoom ${scale}`).toBeLessThanOrEqual(label - 2.5 / scale + 0.01);
  }
  expect(await ring.evaluate((element) => element.tagName)).toBe('path');

  // From the Navigator, keys on it: the focus ring placed outside the choice's ring once the choice is
  // selected, and round the node alone once the selection is gone.
  await tools.getByRole('button', { name: 'Fit to view' }).click();
  const data = dataOf(file.html);
  const index = Number(await choice.getAttribute('data-node'));
  const own = data.outline.findIndex((each) => each.node === index && !each.reference);
  expect(own).toBeGreaterThan(0);
  const row = (at: number) => reader.locator(`#case [role=treeitem][data-row="${at}"]`);
  await row(own - 1).click();
  await expect(lines).toHaveCount(2);
  await reader.keyboard.press('ArrowDown');
  await expect(row(own)).toBeFocused();
  await reader.keyboard.press('Enter');
  await expect(row(own)).toHaveAttribute('aria-selected', 'true');
  await expect(lines).toHaveCount(2);
  /** The clear CSS px between the focus ring's inner side and what is drawn round the node, on each side. */
  const clear = () =>
    reader.evaluate(() => {
      const svg = document.querySelector('#case .afv-stage svg') as SVGSVGElement;
      const scale = svg.getScreenCTM()!.a;
      const box = (selector: string) => (svg.querySelector(selector) as SVGGraphicsElement).getBBox();
      const focus = box('.afv-ring');
      const last = [...svg.querySelectorAll('.afv-selection')].at(-1) as SVGGraphicsElement | undefined;
      const marked = last ? last.getBBox() : null;
      return { focus: { x: focus.x, y: focus.y, width: focus.width, height: focus.height }, marked: marked && { x: marked.x, y: marked.y, width: marked.width, height: marked.height }, scale };
    });
  const selected = await clear();
  // The ring's inner side (1px in from its middle) at least 3px plus half the choice's 1px line from the line's middle.
  expect((selected.marked!.y - selected.focus.y) * selected.scale).toBeGreaterThanOrEqual(1 + 3 + 0.5 - 0.01);
  expect((selected.marked!.x - selected.focus.x) * selected.scale).toBeGreaterThanOrEqual(1 + 3 + 0.5 - 0.01);
  // Another row selected by keys: the choice's ring gone, and the focus ring round its node at the plain distance.
  await reader.keyboard.press('ArrowUp');
  await reader.keyboard.press('Enter');
  await expect(row(own - 1)).toHaveAttribute('aria-selected', 'true');
  await reader.keyboard.press('ArrowDown');
  const after = await clear();
  const bounds = data.nodes[index].bounds;
  expect(after.focus.y).toBeCloseTo(bounds[1] - (Math.max(1, after.scale) / 2 + 3 + 1) / after.scale, 3);
});
