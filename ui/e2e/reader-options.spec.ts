// What readers can see (X4 of docs/roadmap/diagram-export.md): the
// interactive page's checkboxes, each on and off in the file opened from disk;
// the glossary's terms as toggletips that follow WCAG 1.4.13 (hoverable,
// persistent, dismissed with Escape) and as a list; every module a view, an
// away element's compartment and a link opening the right one (DX21); the
// SACM details; and, with all of it, the page's policy holding and nothing
// requested. WebKit reports the style Playwright puts in a page to take a
// screenshot as a violation of its policy: the page is checked before each.

import { expect, test, type Locator, type Page, type TestInfo } from '@playwright/test';
import { readFileSync } from 'node:fs';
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

type Choice = Partial<Record<'descriptions' | 'glossary' | 'modules' | 'sacm', boolean>>;

const WORDS = {
  en: { file: 'File', exportMenu: 'Export', item: 'Interactive Diagram…' },
  ja: { file: 'ファイル', exportMenu: '書き出し', item: 'インタラクティブなダイアグラム…' },
};

/** The dialog opened, in `language`. */
async function dialogOpened(page: Page, language: 'en' | 'ja' = 'en') {
  const words = WORDS[language];
  await page.getByRole('menuitem', { name: words.file, exact: true }).click();
  await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.exportMenu, exact: true }).click();
  await page.getByRole('menuitem', { name: words.item }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
}

/** File ▸ Export ▸ Interactive Diagram… with the checkboxes set as `choice` says, exported, the file kept in the test's output. */
async function exported(page: Page, info: TestInfo, choice: Choice = {}, language: 'en' | 'ja' = 'en') {
  await dialogOpened(page, language);
  for (const [key, on] of Object.entries(choice)) {
    const box = page.getByTestId(`export-page-${key}`);
    if ((await box.isChecked()) !== on) await box.click();
  }
  const download = page.waitForEvent('download');
  await page.getByTestId('export-page-export').click();
  const done = await download;
  const name = `${Object.entries(choice)
    .map(([key, on]) => `${key}-${on ? 'on' : 'off'}`)
    .join('_')}-${done.suggestedFilename()}`;
  const path = info.outputPath(name);
  await done.saveAs(path);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  return { path, html: readFileSync(path, 'utf-8') };
}

interface Node {
  id: string;
  identifier: string;
  statement?: string;
  terms?: { term: number }[];
  sacm?: { class: string; declaration?: string };
  opens?: { package: string; select?: string };
  away?: { module: string };
}
interface View {
  title: string;
  module?: { id: string; identifier: string };
  nodes: Node[];
}
interface Data extends View {
  glossary?: { value: string; name?: string; definition?: string }[];
  modules?: View[];
}

function dataOf(html: string): Data {
  const start = html.indexOf('<script type="application/json" id="af-data">');
  const open = html.indexOf('>', start) + 1;
  return JSON.parse(html.slice(open, html.indexOf('</script>', open))) as Data;
}

/** The file at `path` opened from disk, `hash` after it, with every request and every violation of its policy recorded. */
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
  const seen = () => page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
  // Those the screenshots made, which are not the page's.
  let taken = 0;
  const violations = async () => (await seen()).slice(taken);
  const outside = () => requests.filter((each) => !each.startsWith('data:') && each.split('#')[0] !== url);
  /** A screenshot, the page having broken no policy before it. */
  const shot = async (path: string) => {
    expect(await violations()).toEqual([]);
    await page.screenshot({ path });
    await page.waitForTimeout(50);
    taken = (await seen()).length;
  };
  return { violations, outside, shot };
}

/** Tab until the focus is on what `is` says, at most 30 presses. */
async function tabTo(page: Page, is: (element: Element) => boolean, key: 'Tab' | 'Shift+Tab' = 'Tab') {
  for (let presses = 0; presses < 30; presses++) {
    if (await page.evaluate(`(${is.toString()})(document.activeElement)`)) return;
    await page.keyboard.press(key);
  }
  throw new Error('not reached by Tab');
}

/** A node in the drawing. */
const drawnNode = (page: Page, index: number) => page.locator(`#case .afv-stage g[data-node="${index}"]`);
/** A node's own row in the Argument Navigator, not a reference to it. */
const treeItem = (page: Page, index: number) => page.locator(`#case [role=treeitem][data-node="${index}"]:not(.afv-reference)`);
/** A click on a node's top left, where its identifier is, clear of the terms and the compartment over it. */
const clickNode = (page: Page, index: number) => drawnNode(page, index).click({ position: { x: 8, y: 6 } });
const indexOf = (view: View, identifier: string) => view.nodes.findIndex((node) => node.identifier === identifier);

test('each thing readers can see is in the file only when its checkbox is on, and is kept for the next export', async ({ page, context }, info) => {
  // Five exports, each packed and opened.
  test.slow();
  await opened(page, 'terms.sacm.xmi');
  // A case of one module is not offered modules.
  await dialogOpened(page);
  await expect(page.getByTestId('export-page-readers')).toBeVisible();
  for (const [key, on] of [
    ['descriptions', true],
    ['glossary', true],
    ['sacm', false],
    ['evidence', false],
    ['problems', false],
    ['findings', false],
  ] as const) {
    await expect(page.getByTestId(`export-page-${key}`)).toBeChecked({ checked: on });
  }
  // Each a short label, with no sentence beside it, and nothing else in the
  // dialog: no choice of where it goes, no note of what it holds (UT9).
  await expect(page.getByRole('dialog').locator('p')).toHaveCount(0);
  await expect(page.getByRole('dialog').getByRole('radio')).toHaveCount(0);
  await expect(page.getByRole('dialog').getByRole('checkbox')).toHaveCount(6);
  await page.getByRole('dialog').screenshot({ path: info.outputPath('dialog.png') });
  await expect(page.getByTestId('export-page-modules')).toHaveCount(0);
  await page.getByRole('button', { name: 'Cancel' }).click();

  // Everything on.
  const all = await exported(page, info, { descriptions: true, glossary: true, sacm: true });
  const data = dataOf(all.html);
  expect(data.glossary?.map((term) => term.value)).toEqual(['ODD', 'hazard', 'safety case', 'ISO 26262']);
  expect(data.nodes.every((node) => node.sacm?.class)).toBe(true);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  const { violations, outside, shot } = await openedFromDisk(reader, all.path);
  const g1 = indexOf(data, 'G1');
  await clickNode(reader, g1);
  const details = reader.locator('#case .afv-details');
  await expect(details.locator('dt', { hasText: 'Description' })).toHaveCount(1);
  await expect(details.locator('.afv-description')).toHaveText(data.nodes[g1].statement!);
  await expect(details.locator('button.afv-term')).toHaveText(['safety case', 'ODD']);
  await expect(details.locator('dt', { hasText: 'SACM class' })).toHaveCount(1);
  await expect(details).toContainText('Claim');
  await expect(details).toContainText('asserted');
  const glossary = reader.getByRole('region', { name: 'Glossary' });
  await expect(glossary.locator('dt')).toHaveText(['Operational design domain (ODD)', 'Hazard (hazard)', 'Safety case (safety case)', 'ISO 26262']);
  await expect(glossary).toContainText('The conditions under which the system is designed to operate.');
  await expect(glossary).toContainText('No definition');
  await shot(info.outputPath('everything.png'));
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);

  // Kept: the dialog opens as it was left.
  await dialogOpened(page);
  await expect(page.getByTestId('export-page-sacm')).toBeChecked();
  await page.getByRole('button', { name: 'Cancel' }).click();

  // Everything off.
  const none = await exported(page, info, { descriptions: false, glossary: false, sacm: false });
  const bare = dataOf(none.html);
  expect(bare.glossary).toBeUndefined();
  expect(bare.nodes.some((node) => node.statement !== undefined || node.terms !== undefined || node.sacm !== undefined)).toBe(false);
  const plain = await context.newPage();
  await plain.setViewportSize({ width: 1280, height: 800 });
  const opened2 = await openedFromDisk(plain, none.path);
  await clickNode(plain, indexOf(bare, 'G1'));
  const plainDetails = plain.locator('#case .afv-details');
  await expect(plainDetails.getByRole('heading')).toContainText('G1');
  await expect(plainDetails.locator('dt', { hasText: 'Description' })).toHaveCount(0);
  await expect(plainDetails.locator('dt', { hasText: 'SACM class' })).toHaveCount(0);
  await expect(plain.getByRole('region', { name: 'Glossary' })).toHaveCount(0);
  await expect(plain.locator('#case .afv-hit-term')).toHaveCount(0);
  await expect(plain.getByRole('button', { name: 'Glossary' })).toHaveCount(0);
  // The drawing is the argument as drawn, whatever is chosen.
  expect(await plain.locator('#case .af-nodes').textContent()).toContain(data.nodes[g1].statement!.split(' ')[0]);
  expect(await opened2.violations()).toEqual([]);
  expect(opened2.outside()).toEqual([]);

  // Each alone: the descriptions without the glossary have no terms.
  const descriptions = dataOf((await exported(page, info, { descriptions: true, glossary: false, sacm: false })).html);
  expect(descriptions.nodes.find((node) => node.identifier === 'G1')?.statement).toBe(data.nodes[g1].statement);
  expect(descriptions.glossary).toBeUndefined();
  const terms = dataOf((await exported(page, info, { descriptions: false, glossary: true, sacm: false })).html);
  expect(terms.glossary?.length).toBe(4);
  expect(terms.nodes.some((node) => node.statement !== undefined)).toBe(false);
  expect(terms.nodes.find((node) => node.identifier === 'G1')?.terms?.length).toBe(2);
});

test('a term’s definition is a toggletip: by keyboard with Escape, and by the pointer, hoverable and persistent', async ({ page, context }, info) => {
  await opened(page, 'terms.sacm.xmi');
  const file = await exported(page, info, { descriptions: true, glossary: true });
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  const { violations, outside, shot } = await openedFromDisk(reader, file.path);
  const tip = reader.locator('#case-tip');
  await expect(tip).toBeHidden();

  // By keyboard: the Navigator, Enter for the details, back to the term, Enter to open, Escape to close.
  await tabTo(reader, (element) => element.getAttribute('role') === 'treeitem');
  const g1 = indexOf(data, 'G1');
  while ((await reader.evaluate(() => document.activeElement?.getAttribute('data-node'))) !== String(g1)) await reader.keyboard.press('ArrowDown');
  await reader.keyboard.press('Enter');
  // The details are beside the Navigator, before it: back one stop and more.
  await tabTo(reader, (element) => element.classList.contains('afv-term') && element.textContent === 'safety case', 'Shift+Tab');
  const term = reader.locator('#case .afv-term').first();
  await expect(term).toBeFocused();
  await expect(term).toHaveText('safety case');
  await expect(term).toHaveAttribute('aria-expanded', 'false');
  await reader.keyboard.press('Enter');
  await expect(tip).toBeVisible();
  await expect(tip).toHaveAttribute('aria-live', 'polite');
  await expect(tip).toContainText('Safety case');
  await expect(tip).toContainText('A structured argument that a system is acceptably safe.');
  await expect(term).toHaveAttribute('aria-expanded', 'true');
  await shot(info.outputPath('toggletip-keyboard.png'));
  await reader.keyboard.press('Escape');
  await expect(tip).toBeHidden();
  await expect(term).toBeFocused();
  await expect(term).toHaveAttribute('aria-expanded', 'false');
  // Escape closed the tip, not the details.
  await expect(reader.locator('#case .afv-details')).toBeVisible();
  // Pressed again, it opens; pressed once more, it closes.
  await reader.keyboard.press('Space');
  await expect(tip).toBeVisible();
  await reader.keyboard.press('Space');
  await expect(tip).toBeHidden();

  // By the pointer, on a term in the drawing.
  const hit = reader.locator(`#case .afv-hit-term[data-term-of="${g1}"]`).first();
  const box = (await hit.boundingBox())!;
  await reader.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await expect(tip).toBeVisible();
  await expect(tip).toContainText('Safety case');
  // Hoverable: the pointer moves onto the definition and it stays.
  const tipBox = (await tip.boundingBox())!;
  await reader.mouse.move(box.x + box.width / 2, tipBox.y + 2, { steps: 4 });
  await reader.mouse.move(tipBox.x + tipBox.width / 2, tipBox.y + tipBox.height / 2, { steps: 4 });
  await reader.waitForTimeout(500);
  await expect(tip).toBeVisible();
  // Dismissable: Escape, the pointer where it is.
  await reader.keyboard.press('Escape');
  await expect(tip).toBeHidden();
  // Persistent: a click on the term selects its node and keeps the definition until closed.
  await reader.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await reader.mouse.down();
  await reader.mouse.up();
  await expect(tip).toBeVisible();
  await expect(treeItem(reader, g1)).toHaveAttribute('aria-selected', 'true');
  const stage = (await reader.locator('#case .afv-stage').boundingBox())!;
  await reader.mouse.move(stage.x + 5, stage.y + 5);
  await reader.waitForTimeout(700);
  await expect(tip).toBeVisible();
  await shot(info.outputPath('toggletip-pointer.png'));
  // A click elsewhere closes it.
  await reader.mouse.click(stage.x + 5, stage.y + 5);
  await expect(tip).toBeHidden();
  // The glossary's text is not drawn, so it is in the reader's own face, not a subset that lacks its letters.
  for (const shown of [reader.locator('#case .afv-glossary dd').first(), reader.locator('#case .afv-glossary dt').first()]) {
    expect(await shown.evaluate((element) => getComputedStyle(element).fontFamily)).not.toMatch(/AF Export/);
  }
  // Placing the tip broke no policy: its place is set through the CSSOM.
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);
});

test('every module is a view: a compartment opens the module of what it repeats, and a link opens the module that holds its node', async ({ page, context }, info) => {
  await opened(page, 'modular.sacm.xmi');
  // Modules are offered, and on, for a case of more than one.
  await dialogOpened(page);
  await expect(page.getByTestId('export-page-modules')).toBeChecked();
  await page.getByRole('button', { name: 'Cancel' }).click();
  const file = await exported(page, info, { modules: true, sacm: true });
  const data = dataOf(file.html);
  expect(data.module).toBeUndefined();
  const modules = data.modules ?? [];
  expect(modules.map((view) => view.module?.identifier)).toEqual(expect.arrayContaining(['Braking']));

  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  const { violations, outside, shot } = await openedFromDisk(reader, file.path);
  const picker = reader.getByRole('combobox', { name: 'Diagram' });
  await expect(picker).toHaveValue('0');
  await expect(picker.locator('option')).toHaveCount(1 + modules.length);

  // A click on the compartment opens Braking with BG1 selected.
  const away = data.nodes.findIndex((node) => node.id === 'away_goal_cited');
  const braking = 1 + modules.findIndex((view) => view.module?.id === data.nodes[away].opens!.package);
  await reader.locator(`#case .afv-hit-open[data-open="${away}"]`).click();
  await expect(picker).toHaveValue(String(braking));
  await expect(reader.locator('#case .afv-title')).toHaveText(modules[braking - 1].title);
  // The drawing is the module's, not the whole case's, and its title describes its region.
  const drawn = reader.locator('#case svg.af-diagram');
  await expect(drawn.locator('g.af-node')).toHaveCount(modules[braking - 1].nodes.length);
  const region = reader.getByRole('region', { name: 'Diagram', exact: true });
  await expect(region).toBeVisible();
  await expect(region).toHaveAccessibleDescription(new RegExp(`^${modules[braking - 1].title} `));
  const details = reader.locator('#case .afv-details');
  await expect(details.getByRole('heading')).toContainText('BG1');
  const selected = reader.locator('#case [aria-selected=true]');
  await expect(selected).toHaveCount(1);
  await expect(selected).toBeFocused();
  expect(await reader.evaluate(() => location.hash)).toBe('#case.BG1');
  await shot(info.outputPath('module-opened.png'));

  // Back to the whole case by the picker, then the module again by keyboard: Enter, then Open module.
  await picker.selectOption('0');
  await expect(picker).toBeFocused();
  await expect(reader.locator('#case .afv-title')).toHaveText(data.title);
  expect(await reader.evaluate(() => location.hash)).toBe('');
  await treeItem(reader, away).focus();
  await reader.keyboard.press('Enter');
  const opener = details.getByRole('button', { name: 'Open module Braking' });
  await expect(opener).toBeVisible();
  await tabTo(reader, (element) => element.classList.contains('afv-open-module'), 'Shift+Tab');
  await reader.keyboard.press('Enter');
  await expect(picker).toHaveValue(String(braking));
  await expect(selected).toBeFocused();

  // A link to a node only another view holds opens that view (DX21): from Braking, Vehicle's G1.
  const vehicleView = 1 + modules.findIndex((view) => view.nodes.some((node) => node.identifier === 'G1') && !modules[braking - 1].nodes.some((node) => node.identifier === 'G1'));
  expect(vehicleView).toBeGreaterThan(0);
  await reader.evaluate(() => (location.hash = '#case.G1'));
  await expect(picker).toHaveValue(String(vehicleView));
  await expect(details.getByRole('heading')).toContainText('G1');
  await reader.evaluate(() => document.fonts.ready);
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);
  // Each reader page is closed once the test is done with it: WebKit records
  // every open page for the trace, and with four open each step took two to
  // three times as long, past the test's 30 s on CI (#913).
  await reader.close();
  // Opened from the start with the link, the page opens that view too.
  const linked = await context.newPage();
  await linked.setViewportSize({ width: 1280, height: 800 });
  const linkedPolicy = await openedFromDisk(linked, file.path, '#case.BG1');
  await expect(linked.locator('#case .afv-details').getByRole('heading')).toContainText('BG1');
  // The SACM details of an away element are its own: a citation's.
  await linked.locator('#case .afv-view-picker').selectOption('0');
  await clickNode(linked, away);
  await expect(linked.locator('#case .afv-details')).toContainText('asCited');
  await linked.evaluate(() => document.fonts.ready);
  expect(await linkedPolicy.violations()).toEqual([]);
  expect(linkedPolicy.outside()).toEqual([]);
  await linked.close();

  // Exported with Braking shown, a link to Vehicle's G1 opens Vehicle's view as the page opens, and the
  // view first mounted is torn down whole: one view's listener for links is live, not two.
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^Braking\b/ }).click();
  const fromBraking = await exported(page, info, { modules: true });
  const shownData = dataOf(fromBraking.html);
  expect(shownData.module?.id).toBe('pkg_braking');
  const vehicle = 1 + (shownData.modules ?? []).findIndex((view) => view.module?.id === 'pkg_vehicle');
  expect(vehicle).toBeGreaterThan(0);
  const startedThere = await context.newPage();
  await startedThere.setViewportSize({ width: 1280, height: 800 });
  // Which of the page's listeners for a link are live: one view's, however the page opened.
  await startedThere.addInitScript(() => {
    const live = new Set<unknown>();
    const add = EventTarget.prototype.addEventListener;
    const remove = EventTarget.prototype.removeEventListener;
    EventTarget.prototype.addEventListener = function (this: EventTarget, type: string, listener: EventListenerOrEventListenerObject | null, options?: boolean | AddEventListenerOptions) {
      if (this === window && type === 'hashchange') live.add(listener);
      return add.call(this, type, listener, options);
    };
    EventTarget.prototype.removeEventListener = function (this: EventTarget, type: string, listener: EventListenerOrEventListenerObject | null, options?: boolean | EventListenerOptions) {
      if (this === window && type === 'hashchange') live.delete(listener);
      return remove.call(this, type, listener, options);
    };
    (window as unknown as { __linkListeners: () => number }).__linkListeners = () => live.size;
  });
  const startedPolicy = await openedFromDisk(startedThere, fromBraking.path, '#case.G1');
  await expect(startedThere.locator('#case .afv-view-picker')).toHaveValue(String(vehicle));
  await expect(startedThere.locator('#case .afv-details').getByRole('heading')).toContainText('G1');
  expect(await startedThere.evaluate(() => (window as unknown as { __linkListeners: () => number }).__linkListeners())).toBe(1);
  expect(await startedPolicy.violations()).toEqual([]);
  expect(startedPolicy.outside()).toEqual([]);
});

test('a module reference opens its module with nothing selected, and the link then names no node', async ({ page, context }, info) => {
  await opened(page, 'modular-references.sacm.xmi');
  const file = await exported(page, info, { modules: true });
  const data = dataOf(file.html);
  const reference = data.nodes.findIndex((node) => node.opens !== undefined && node.opens.select === undefined);
  expect(reference).toBeGreaterThanOrEqual(0);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  const { violations, outside } = await openedFromDisk(reader, file.path);
  await treeItem(reader, reference).click();
  // The reference is linked (by its SACM id where its identifier names its module's node too).
  expect(await reader.evaluate(() => location.hash)).toMatch(/^#case\./);
  await reader.locator('#case .afv-open-module').click();
  const itsModule = 1 + (data.modules ?? []).findIndex((view) => view.module?.id === data.nodes[reference].opens!.package);
  expect(itsModule).toBeGreaterThan(0);
  await expect(reader.locator('#case .afv-view-picker')).toHaveValue(String(itsModule));
  await expect(reader.locator('#case [role=treeitem][aria-selected=true]')).toHaveCount(0);
  expect(await reader.evaluate(() => location.hash)).toBe('');
  // Reloaded, the page opens as it was left: the whole case, nothing selected.
  await reader.reload();
  await expect(reader.locator('#case .afv-view-picker')).toHaveValue('0');
  await expect(reader.locator('#case [role=treeitem][aria-selected=true]')).toHaveCount(0);
  expect(await violations()).toEqual([]);
  expect(outside()).toEqual([]);
});

test('on a narrow screen the panes stay under the drawing when one of them is hidden', async ({ page, context }, info) => {
  await opened(page, 'terms.sacm.xmi');
  const file = await exported(page, info, { glossary: true });
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 600, height: 900 });
  const { shot } = await openedFromDisk(reader, file.path);
  const stage = reader.locator('#case .afv-stage');
  const navigator = reader.locator('#case .afv-navigator');
  const glossary = reader.locator('#case .afv-glossary');
  const under = async (pane: Locator) => {
    const drawing = (await stage.boundingBox())!;
    const box = (await pane.boundingBox())!;
    expect(box.y).toBeGreaterThanOrEqual(drawing.y + drawing.height - 1);
  };
  await under(navigator);
  await under(glossary);
  await reader.getByRole('button', { name: 'Argument Navigator' }).click();
  await expect(navigator).toBeHidden();
  await under(glossary);
  await shot(info.outputPath('narrow-navigator-hidden.png'));
  await reader.getByRole('button', { name: 'Argument Navigator' }).click();
  await reader.getByRole('button', { name: 'Glossary' }).click();
  await expect(glossary).toBeHidden();
  await under(navigator);
});

test('without modules, a compartment selects its node and opens nothing', async ({ page, context }, info) => {
  await opened(page, 'modular.sacm.xmi');
  const file = await exported(page, info, { modules: false });
  const data = dataOf(file.html);
  expect(data.modules).toBeUndefined();
  const reader = await context.newPage();
  await openedFromDisk(reader, file.path);
  await expect(reader.locator('#case .afv-view-picker')).toHaveCount(0);
  await expect(reader.locator('#case .afv-hit-open')).toHaveCount(0);
  const away = data.nodes.findIndex((node) => node.id === 'away_goal_cited');
  await clickNode(reader, away);
  await expect(reader.locator('#case .afv-details').getByRole('heading')).toContainText('BG1');
  await expect(reader.locator('#case .afv-open-module')).toHaveCount(0);
});

test('in Japanese, the glossary, the toggletip and the view picker are in its words', async ({ page, context }, info) => {
  await opened(page, 'terms.sacm.xmi', 'ja');
  const file = await exported(page, info, { descriptions: true, glossary: true, sacm: true }, 'ja');
  // What the file is and holds, said in Japanese once it is written (X10, X11 of the UI text plan).
  await expect(page.getByTestId('status')).toHaveText('terms.html をダウンロードしました。どのブラウザーでも開けます。すべての要素のテキストを含みます。');
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1280, height: 800 });
  const { violations, shot } = await openedFromDisk(reader, file.path);
  const glossary: Locator = reader.getByRole('region', { name: '用語集' });
  await expect(glossary).toContainText('システムが動作するよう設計された条件。');
  await clickNode(reader, indexOf(data, 'G1'));
  const details = reader.locator('#case .afv-details');
  await expect(details.locator('dt', { hasText: '説明' })).toHaveCount(1);
  await expect(details.locator('dt', { hasText: 'SACM クラス' })).toHaveCount(1);
  await details.locator('.afv-term', { hasText: 'ODD' }).click();
  await expect(reader.locator('#case-tip')).toContainText('システムが動作するよう設計された条件。');
  await shot(info.outputPath('japanese.png'));
  expect(await violations()).toEqual([]);
});
