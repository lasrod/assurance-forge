// Element Properties' own texts read only, beside their label: the label on
// the value's first line, one line or many, as DATUM's Field puts it
// (#1281); an identifier, a location or a code broken as an address, between
// any two characters, as DATUM's ReadOnlyField mono breaks it (#1311); and a
// list of codes broken between codes, a code inside only where it is wider
// than the line.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { toPage } from './canvasPoint';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light`);
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

async function select(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const line = node.text.find((each) => each.role === 'identifier')!;
  const point = await toPage(page, { x: line.x + 2, y: line.baseline - line.size / 3 });
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** The middle of the first line of `element`'s text, and how many lines it has. */
function firstLine(element: Locator) {
  return element.evaluate((value) => {
    const range = document.createRange();
    range.selectNodeContents(value);
    const lines = new Set([...range.getClientRects()].filter((rect) => rect.width > 0).map((rect) => Math.round(rect.top)));
    const text = document.createTreeWalker(value, NodeFilter.SHOW_TEXT).nextNode()!;
    range.setStart(text, 0);
    range.setEnd(text, 1);
    const first = range.getBoundingClientRect();
    return { middle: first.top + first.height / 2, lines: lines.size };
  });
}

test('a label read only is on its value’s first line when the value wraps (#1281)', async ({ page }) => {
  await opened(page, 'untagged.sacm.xmi');
  await select(page, 'Sn1');
  const cites = page.getByTestId('element-cites');
  const row = cites.locator('xpath=..');
  // Long enough to wrap in the dock, as a Resource's name does in a narrower one.
  await cites.evaluate((value) => {
    value.append(' and the report of the second run, on the wet track, with the brakes cold');
  });
  const value = await firstLine(cites);
  const label = await firstLine(row.locator('.af-text-label'));
  expect(value.lines, JSON.stringify(value)).toBeGreaterThan(1);
  expect(Math.abs(label.middle - value.middle), JSON.stringify({ label, value })).toBeLessThan(2);
});

test('an identifier read only breaks as an address, as DATUM’s ReadOnlyField mono (#1311)', async ({ page }) => {
  // An away element's identifier is read only: it is the cited element's (MX14).
  await opened(page, 'modular.sacm.xmi');
  await select(page, 'away_goal_cited');
  const breaking = (element: Locator) => element.evaluate((value) => ({ wordBreak: getComputedStyle(value).wordBreak, overflowWrap: getComputedStyle(value).overflowWrap }));
  expect(await breaking(page.getByTestId('element-identifier'))).toEqual({ wordBreak: 'break-all', overflowWrap: 'anywhere' });
});

test('a list of codes breaks between codes, and inside one only where it is wider than the line (#1311)', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  // A citation of its own package: drawn neutral, with its code (R22).
  await select(page, 'cites_own');
  const codes = page.getByTestId('element-codes');
  await expect(codes.locator('.af-code')).toHaveCount(1);
  // Three codes, as the panel draws a list of them, in a line with room for
  // one code and the "AF-" of the next: each code is whole on a line of its
  // own, not broken after "AF-" as prose, nor anywhere as an address.
  const pieces = await codes.evaluate((value) => {
    const code = value.querySelector('.af-code')!;
    const width = code.getBoundingClientRect().width;
    // As the panel draws all but the last: the comma in the code's box.
    const listed = () => Object.assign(code.cloneNode(true) as HTMLElement, { textContent: `${code.textContent},` });
    value.prepend(listed(), ' ', listed(), ' ');
    value.style.boxSizing = 'content-box';
    value.style.inlineSize = `calc(${width}px + 6ch)`;
    return [...value.querySelectorAll('.af-code')].map((span) => {
      const range = document.createRange();
      range.selectNodeContents(span);
      return new Set([...range.getClientRects()].filter((rect) => rect.width > 0).map((rect) => Math.round(rect.top))).size;
    });
  });
  expect(pieces, JSON.stringify(pieces)).toEqual([1, 1, 1]);
  // Narrower than a code: it breaks inside, as an address does, rather than overflow.
  const overflow = await codes.evaluate((value) => {
    value.style.inlineSize = '4ch';
    return value.scrollWidth - value.clientWidth;
  });
  expect(overflow).toBeLessThanOrEqual(0);
  // A code broken inside keeps the label on the value's first line (#1281).
  const value = await firstLine(codes);
  const label = await firstLine(codes.locator('xpath=..').locator('.af-text-label'));
  expect(Math.abs(label.middle - value.middle), JSON.stringify({ label, value })).toBeLessThan(2);
});
