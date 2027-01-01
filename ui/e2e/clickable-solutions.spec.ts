// Clickable solutions (#1038, docs/roadmap/clickable-solutions.md): an http
// or https address in a location, or drawn in a node's name or statement,
// opens in four places: Element Properties, the node's menu (Open evidence,
// Open link), the canvas and the evidence register. In the browser a new
// tab opens it, `noopener noreferrer`; anything else is text. No request
// leaves the machine: every address outside the page is answered here.

import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { toPage, zoomInOn } from './canvasPoint';

const SAMPLE = 'links.sacm.xmi';
const HIL = 'https://wiki.example.org/display/SAF/HIL-run-0412';
const PLAN = 'https://example.org/safety/plan';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const table = (page: Page) => page.getByRole('grid', { name: 'Evidence' });
const row = (page: Page, id: string) => table(page).locator(`tbody tr[data-id="${id}"]`);

/** Every address outside the page is answered here, so a tab that opens loads nothing from the network. */
async function offline(context: BrowserContext) {
  await context.route(/^https?:\/\/(?!(?:localhost|127\.0\.0\.1)[:/])/, (route) => route.fulfill({ status: 200, contentType: 'text/html', body: '<title>evidence</title>' }));
}

async function opened(page: Page, query = '') {
  await offline(page.context());
  await page.goto(`/?sample=${SAMPLE}${query}`);
  // The hook is set once the page has started: undefined before.
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
}

/** The tab a step opens: its address, and that it has no handle on the application. */
async function opensTab(page: Page, step: () => Promise<void>): Promise<{ url: string; opener: boolean }> {
  const tab = page.context().waitForEvent('page');
  await step();
  const opened = await tab;
  await opened.waitForLoadState();
  const result = { url: opened.url(), opener: await opened.evaluate(() => window.opener !== null) };
  await opened.close();
  return result;
}

/** A node selected by a click at its left edge, away from its ID and any address in its text. */
async function select(page: Page, id: string) {
  const { rect } = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!.shape;
  const point = await toPage(page, { x: rect.x + rect.width * 0.04, y: rect.y + rect.height / 2 });
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** The middle of the first line of the address drawn in `id`, on the page. */
async function addressOn(page: Page, id: string) {
  // Close enough to read and click.
  await page.locator('.af-canvas-host').focus();
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const mark = node.links[0];
  expect(mark, `${id} draws an address`).toBeDefined();
  return toPage(page, { x: mark.x + mark.width / 2, y: mark.baseline - mark.size / 3 });
}

/** Zooms until the drawn text is readable, so its links are live. */
async function readable(page: Page) {
  await page.locator('.af-canvas-host').focus();
  for (let step = 0; step < 6 && (await hook(page)).viewport!.scale < 1; step += 1) await page.keyboard.press('+');
}

/** A link's words as they are seen: without what only a screen reader has. */
const shownWords = (link: ReturnType<Page['getByRole']>) =>
  link.evaluateAll((all) =>
    all.map((each) => {
      const seen = each.cloneNode(true) as Element;
      seen.querySelectorAll('.datum-visually-hidden').forEach((part) => part.remove());
      return seen.textContent;
    }),
  );

test.describe('the ID of a Solution (#2019)', () => {
  /** The link drawn on the ID of `id`, or none. */
  const onId = async (page: Page, id: string) => {
    const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
    const line = node.text.find((each) => each.role === 'identifier')!;
    return { mark: node.links.find((each) => each.baseline === line.baseline), point: { x: line.x + line.width / 2, y: line.baseline - line.size / 3 } };
  };

  test('opens its one web address by a click, and with Ctrl or a tap selects', async ({ page }) => {
    await opened(page);
    const { mark, point } = await onId(page, 'Sn1');
    expect(mark).toBeDefined();
    await zoomInOn(page, { x: mark!.x, y: mark!.baseline - mark!.size, width: mark!.width, height: mark!.size }, 12);
    const on = await toPage(page, point);
    await page.mouse.move(on.x, on.y);
    await expect(page.getByTestId('link-address')).toContainText(HIL);
    expect(await opensTab(page, () => page.mouse.click(on.x, on.y))).toEqual({ url: HIL, opener: false });
    expect((await hook(page)).selected).toBeNull();
    await page.keyboard.down('ControlOrMeta');
    await page.mouse.click(on.x, on.y);
    await page.keyboard.up('ControlOrMeta');
    await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  });

  test('is no link where it cites several addresses, or none that opens', async ({ page }) => {
    await opened(page);
    expect((await onId(page, 'Sn2')).mark).toBeUndefined();
    expect((await onId(page, 'Sn4')).mark).toBeUndefined();
  });
});

test.describe('Element Properties', () => {
  test('a location that is a web address has a link under its field, which opens it in a new tab', async ({ page }) => {
    await opened(page);
    await select(page, 'Sn1');
    const links = page.getByTestId('location-links');
    // The address is the field's to show: the link's name carries it, and its tooltip on focus and hover (#1950).
    const link = links.getByRole('link', { name: `Open link ${HIL} (opens in a new tab)`, exact: true });
    await expect(link).toBeVisible();
    await expect(shownWords(link)).resolves.toEqual(['Open link']);
    await expect(link).toHaveAttribute('href', HIL);
    await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
    expect(await opensTab(page, () => link.click())).toEqual({ url: HIL, opener: false });
    await expect(status(page)).toHaveText(`Opening ${HIL} in a new tab.`);
    // By the keyboard: Tab from the field reaches it, and Enter opens it.
    await page.getByTestId('element-location').focus();
    await page.keyboard.press('Tab');
    await expect(link).toBeFocused();
    await expect(page.getByRole('tooltip')).toHaveText(HIL);
    expect(await opensTab(page, () => page.keyboard.press('Enter'))).toEqual({ url: HIL, opener: false });
  });

  test('a long address is written once, in its field, and its link stays on one line (#1950)', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await opened(page);
    await select(page, 'Sn1');
    const long = `${HIL}/${'a-long-part-of-an-address/'.repeat(12)}report?id=0412`;
    const field = page.getByTestId('element-location');
    await field.fill(long);
    await field.press('Enter');
    const link = page.getByTestId('location-links').getByRole('link');
    await expect(link).toHaveAttribute('href', long);
    await expect(shownWords(link)).resolves.toEqual(['Open link']);
    expect(await link.evaluate((element) => element.getClientRects().length)).toBe(1);
    const { height } = (await page.getByTestId('location-links').boundingBox())!;
    expect(height).toBeLessThan(28);
  });

  test('each address in a location is a link, a host not in ASCII in punycode; a path is none', async ({ page }) => {
    await opened(page);
    await select(page, 'Sn2');
    const lists = page.getByTestId('location-links');
    // Locations 1 and 2 hold addresses; location 3, a Windows path, none.
    await expect(lists).toHaveCount(2);
    await expect(lists.nth(0).getByRole('link')).toHaveText(['Open link 1 https://ex.org/r/0412 (opens in a new tab)', 'Open link 2 https://ex.org/r/0412/annex-b (opens in a new tab)']);
    await expect(lists.nth(1).getByRole('link')).toHaveAttribute('href', 'https://xn--r8jz45g.jp/%E5%A0%B1%E5%91%8A');
    await expect(lists.nth(1).getByRole('link')).toContainText('https://xn--r8jz45g.jp/');
    await expect(page.getByRole('list', { name: 'Web addresses in Location 3' })).toHaveCount(0);
    // Room for a finger between the two: 24px from centre to centre (WCAG 2.5.8).
    const centres = await lists.nth(0).getByRole('link').evaluateAll((links) => links.map((link) => link.getBoundingClientRect()).map((box) => box.top + box.height / 2));
    expect(centres[1]! - centres[0]!).toBeGreaterThanOrEqual(24);
    // One (?) says what opens, on the first location.
    await expect(page.getByTestId('element-location-tip')).toHaveCount(1);
    // A script is text everywhere.
    await select(page, 'Sn4');
    await expect(page.getByTestId('location-links')).toHaveCount(0);
  });
});

test.describe('Element Properties, the drawn text', () => {
  test('an address in a name or description is a link under the description, as the canvas draws it', async ({ page }) => {
    await opened(page);
    await select(page, 'G1');
    const list = page.getByRole('list', { name: 'Web addresses in its name and description' });
    const link = list.getByRole('link', { name: `Open link ${PLAN} (opens in a new tab)`, exact: true });
    await expect(link).toHaveAttribute('href', PLAN);
    expect(await opensTab(page, () => link.click())).toEqual({ url: PLAN, opener: false });
    // In prose, the bracket and the stop are not the address's.
    await select(page, 'C1');
    await expect(list.getByRole('link')).toHaveAttribute('href', 'https://www.iso.org/standard/68383.html');
    // A node with none in its text has no list.
    await select(page, 'Sn1');
    await expect(page.getByTestId('text-links')).toHaveCount(0);
  });
});

/** Where a field's text starts, past its border and padding, and where a link's first character does, in page px. */
async function textStart(field: ReturnType<Page['getByTestId']>, link: ReturnType<Page['getByRole']>) {
  const at = await field.evaluate((element) => {
    const style = getComputedStyle(element);
    return element.getBoundingClientRect().left + parseFloat(style.borderInlineStartWidth) + parseFloat(style.paddingInlineStart);
  });
  const linkAt = await link.evaluate((element) => {
    const range = document.createRange();
    const text = document.createTreeWalker(element, NodeFilter.SHOW_TEXT).nextNode()!;
    range.setStart(text, 0);
    range.setEnd(text, 1);
    return range.getBoundingClientRect().left;
  });
  return { field: at, link: linkAt };
}

test.describe('Element Properties, where the links start (#1272)', () => {
  test('a link under a location or a description starts at its field’s text', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await opened(page);
    await select(page, 'Sn1');
    const under = await textStart(page.getByTestId('element-location'), page.getByTestId('location-links').getByRole('link'));
    expect(Math.abs(under.link - under.field), `location ${JSON.stringify(under)}`).toBeLessThan(1);
    await select(page, 'G1');
    const prose = await textStart(page.getByTestId('element-statement'), page.getByTestId('text-links').getByRole('link'));
    expect(Math.abs(prose.link - prose.field), `description ${JSON.stringify(prose)}`).toBeLessThan(1);
  });

  test('in a case of two languages a location’s links are nearer its field than the row below', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    // The Japanese interface gives the case a second language: a location is still one field, in the language the switch shows (#1454).
    await opened(page, '&lang=ja');
    await select(page, 'Sn1');
    const links = page.getByTestId('location-links');
    const gaps = await links.evaluate((list) => {
      const box = list.getBoundingClientRect();
      // The row below: a text drawn in a wrapper of no box of its own, as the
      // Artifact's name is (#1362), by its first row.
      const next = list.nextElementSibling!;
      const below = getComputedStyle(next).display === 'contents' ? next.firstElementChild! : next;
      return { above: box.top - list.previousElementSibling!.getBoundingClientRect().bottom, below: below.getBoundingClientRect().top - box.bottom };
    });
    // As in a case of one language: the row gap over them, and their own 4px more under them.
    expect(Math.abs(gaps.above - 4), JSON.stringify(gaps)).toBeLessThan(1);
    expect(Math.abs(gaps.below - 8), JSON.stringify(gaps)).toBeLessThan(1);
  });
});

test.describe('the node menu', () => {
  test('Open evidence shows its address and opens it, from the keyboard', async ({ page }) => {
    await opened(page);
    await select(page, 'Sn1');
    // Check initial focus with the list of locations ready. A menu already
    // being navigated keeps its focus when a later answer adds an item.
    await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.evidence)).toBe(1);
    await page.keyboard.press('Shift+F10');
    const menu = page.getByRole('menu');
    const item = menu.getByRole('menuitem', { name: 'Open evidence' });
    // First, and its address said and shown before it is chosen.
    await expect(item).toBeFocused();
    await expect(item).toContainText(HIL);
    expect(await opensTab(page, () => page.keyboard.press('Enter'))).toEqual({ url: HIL, opener: false });
    await expect(status(page)).toHaveText(`Opening ${HIL} in a new tab.`);
  });

  test('several addresses each have an item, told apart by the address; none that opens is Open evidence unavailable; another node has Open link', async ({ page }) => {
    await opened(page);
    await select(page, 'Sn2');
    await page.keyboard.press('Shift+F10');
    const menu = page.getByRole('menu');
    const items = menu.getByRole('menuitem', { name: /^Open evidence$/ });
    await expect(items).toHaveCount(3);
    await expect(items.nth(2)).toContainText('https://xn--r8jz45g.jp/');
    await page.keyboard.press('Escape');

    await select(page, 'Sn3');
    await page.keyboard.press('Shift+F10');
    const none = page.getByRole('menu').getByRole('menuitem', { name: /^Open evidence/ });
    await expect(none).toHaveAttribute('aria-disabled', 'true');
    await page.keyboard.press('Escape');

    await select(page, 'G1');
    await page.keyboard.press('Shift+F10');
    const link = page.getByRole('menu').getByRole('menuitem', { name: /^Open link/ });
    await expect(link).toContainText(PLAN);
    expect(await opensTab(page, () => link.click())).toEqual({ url: PLAN, opener: false });
  });
});

test.describe('the node menu, read-only', () => {
  test('a file open read-only offers what a node opens, and nothing that changes it', async ({ page }) => {
    // A GSN Metamodel file opens read-only (GF-1); with no agent reached, its
    // node menu has only what the node's text opens, and Select Line.
    const text = readFileSync('../testdata/sacm/gsn-metamodel.xmi', 'utf8').replace(
      'Brake test report BTR-7.',
      'Brake test report at https://ex.org/btr-7 for the rig.',
    );
    await page.route('**/samples/gsn-metamodel.xmi', (route) => route.fulfill({ status: 200, contentType: 'application/xml', body: text }));
    await offline(page.context());
    await page.goto('/?sample=gsn-metamodel.xmi');
    await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
    await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
    const sn1 = (await hook(page)).diagram!.diagram.nodes.find((each) => each.links.length > 0)!;
    await select(page, sn1.id);
    await page.keyboard.press('Shift+F10');
    const menu = page.getByRole('menu');
    const item = menu.getByRole('menuitem', { name: /^Open (evidence|link)$/ });
    await expect(item).toContainText('https://ex.org/btr-7');
    // And Select Line, which changes nothing (#1291).
    await expect(menu.getByRole('menuitem')).toHaveCount(2);
    await expect(menu.getByRole('menuitem', { name: 'Select Line' })).toHaveCount(1);
    await expect(item).toBeFocused();
    expect(await opensTab(page, () => page.keyboard.press('Enter'))).toEqual({ url: 'https://ex.org/btr-7', opener: false });
  });
});

test.describe('the canvas', () => {
  test('a plain click on an address drawn in a node opens it; Ctrl or ⌘ click selects the node', async ({ page, browserName }) => {
    await opened(page);
    await readable(page);
    const at = await addressOn(page, 'G1');
    // Its address shows on pointing.
    await page.mouse.move(at.x, at.y);
    await expect(page.getByTestId('link-address')).toHaveText(PLAN);
    await expect(page.getByTestId('link-address').locator('.datum-mono')).toHaveText(PLAN);
    expect(await opensTab(page, () => page.mouse.click(at.x, at.y))).toEqual({ url: PLAN, opener: false });
    // The click was the link's, not the node's.
    expect((await hook(page)).selected).toBeNull();
    await expect(status(page)).toHaveText(`Opening ${PLAN} in a new tab.`);

    const pages = page.context().pages().length;
    const modifier = browserName === 'webkit' ? 'Meta' : 'Control';
    await page.keyboard.down(modifier);
    await page.mouse.click(at.x, at.y);
    await page.keyboard.up(modifier);
    await expect.poll(async () => (await hook(page)).selected).toBe('G1');
    expect(page.context().pages().length).toBe(pages);
  });

  test('the address shown on pointing goes when the pointer leaves the canvas', async ({ page }) => {
    await opened(page);
    await readable(page);
    const at = await addressOn(page, 'G1');
    await page.mouse.move(at.x, at.y);
    await expect(page.getByTestId('link-address')).toHaveText(PLAN);
    const box = (await canvas(page).boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y - 4);
    await expect(page.getByTestId('link-address')).toBeHidden();
  });

  test('an address that wraps opens from any of its lines', async ({ page }) => {
    await opened(page);
    // Fitted, the case is drawn large enough for its text to be read and its links live.
    const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === 'Sn5')!;
    expect(node.links.length).toBeGreaterThan(1);
    expect(node.links[0].size * (await hook(page)).viewport!.scale).toBeGreaterThanOrEqual(7);
    const last = node.links[node.links.length - 1];
    const at = await toPage(page, { x: last.x + last.width / 2, y: last.baseline - last.size / 3 });
    const url = 'https://wiki.example.org/display/SAF/field-data-of-the-shuttle-fleet-collected-over-the-whole-of-2026';
    expect(await opensTab(page, () => page.mouse.click(at.x, at.y))).toEqual({ url, opener: false });
  });
});

test.describe('the canvas, by touch', () => {
  test.use({ hasTouch: true });

  test('a tap on an address selects its node and opens nothing', async ({ page }) => {
    await opened(page);
    await readable(page);
    const at = await addressOn(page, 'G1');
    const pages = page.context().pages().length;
    await page.touchscreen.tap(at.x, at.y);
    await expect.poll(async () => (await hook(page)).selected).toBe('G1');
    await page.waitForTimeout(300);
    expect(page.context().pages().length).toBe(pages);
  });
});

test.describe('the evidence register', () => {
  async function register(page: Page) {
    await page.getByRole('button', { name: 'Evidence', exact: true }).click();
    await expect(page.getByTestId('evidence-panel')).toBeVisible();
  }

  test('a click on an address in a Location cell opens it and chooses its row', async ({ page }) => {
    await opened(page);
    await register(page);
    await row(page, 'Sn1').evaluate((element) => element.scrollIntoView({ block: 'center' }));
    const link = row(page, 'Sn1').getByRole('link', { name: `${HIL} (opens in a new tab)` });
    // The cell is one line, cut: a click on the part of the address shown.
    expect(await opensTab(page, () => link.click({ position: { x: 12, y: 6 } }))).toEqual({ url: HIL, opener: false });
    await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
    // A path is text.
    await expect(row(page, 'Sn3').getByRole('link')).toHaveCount(0);
    await expect(row(page, 'Sn4').getByRole('link')).toHaveCount(0);
  });

  test('F2 on a row reaches its links, and Enter opens one', async ({ page }) => {
    await opened(page);
    await register(page);
    await row(page, 'Sn2').evaluate((element) => element.scrollIntoView({ block: 'center' }));
    await row(page, 'Sn2').locator('th, td').first().click();
    await expect.poll(async () => (await hook(page)).selected).toBe('Sn2');
    await page.keyboard.press('F2');
    const first = row(page, 'Sn2').getByRole('link').first();
    await expect(first).toBeFocused();
    await page.keyboard.press('ArrowRight');
    await expect(row(page, 'Sn2').getByRole('link').nth(1)).toBeFocused();
    expect(await opensTab(page, () => page.keyboard.press('Enter'))).toEqual({ url: 'https://ex.org/r/0412/annex-b', opener: false });
  });
});

test('the node menu never offers a replaced address while the evidence register catches up', async ({ page }) => {
  await opened(page);
  await select(page, 'Sn1');
  const field = page.getByTestId('element-location');
  await expect(field).toHaveValue(HIL);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.evidence)).toBe(1);
  await page.evaluate(() => {
    const send = Worker.prototype.postMessage;
    const ready = new Promise<void>((resolve) => window.addEventListener('read-evidence', () => resolve(), { once: true }));
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      if ((args[0] as { method?: string })?.method !== 'evidence') return Reflect.apply(send, this, args);
      Worker.prototype.postMessage = send;
      void ready.then(() => Reflect.apply(send, this, args));
    } as typeof send;
  });
  await field.fill(PLAN);
  await field.press('Enter');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await select(page, 'Sn1');
  await page.keyboard.press('Shift+F10');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  await expect(menu).not.toContainText(HIL);
  await page.evaluate(() => window.dispatchEvent(new Event('read-evidence')));
  await expect(menu.getByRole('menuitem', { name: 'Open evidence' })).toContainText(PLAN);
});
