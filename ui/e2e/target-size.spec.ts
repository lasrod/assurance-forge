// Target size (WCAG 2.2 2.5.8, #1292): menu items, tree rows, list options
// and table rows touch one another, so each is a 24px target on its own; and
// every other target in the panels, menus and dialogs is 24 by 24 or far
// enough from its neighbours, measured over every interactive element's box.
// The 8px splitters where two meet are left to #1295, a way to size a panel
// that needs no drag.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge);

async function opened(page: Page) {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en&theme=light');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
}

/** The lowest height of each kind of row shown, and how many there are. */
function rowHeights(page: Page) {
  return page.evaluate(() => {
    const kinds = {
      menuitem: '[role=menu] :is([role=menuitem], [role=menuitemcheckbox], [role=menuitemradio])',
      treeitem: '[role=treeitem]',
      option: '[role=listbox] [role=option]',
      row: ':is([role=grid], table) tbody :is(tr, [role=row])',
    };
    const out: Record<string, { count: number; lowest: number }> = {};
    for (const [kind, selector] of Object.entries(kinds)) {
      const heights = [...document.querySelectorAll(selector)].map((each) => each.getBoundingClientRect().height).filter((height) => height > 0);
      out[kind] = { count: heights.length, lowest: heights.length ? Math.min(...heights) : 0 };
    }
    return out;
  });
}

/**
 * The targets under 24px that fail 2.5.8's spacing exception: a 24px circle
 * on the target's centre reaches another target, or the circle of another
 * small one. Only what can be pressed is counted: a radio or a checkbox by
 * its label, nothing visually hidden, and a target cut by its scroller is
 * left for where it is scrolled into view. Two targets that overlap are
 * counted too: a press there reaches one of them, maybe not the one meant.
 */
function undersized(page: Page) {
  return page.evaluate(() => {
    const selector =
      'button, a[href], input, select, textarea, [role=button], [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox], [role=treeitem], [role=option], [role=tab], [role=row][tabindex], [role=separator][tabindex], [role=checkbox], [role=radio], [role=switch], summary';
    // Visibility is inherited, and a child can take it back: the element's own. Clipped away: by any ancestor.
    const hidden = (element: Element) => {
      if (getComputedStyle(element).visibility !== 'visible') return true;
      for (let at: Element | null = element; at; at = at.parentElement) {
        const style = getComputedStyle(at);
        if (style.clipPath === 'inset(50%)' || style.clip === 'rect(0px, 0px, 0px, 0px)') return true;
      }
      return element.closest('[inert]') !== null;
    };
    // What its scrollers show of a box.
    const shown = (element: Element) => {
      const box = element.getBoundingClientRect();
      let { left, top, right, bottom } = box;
      for (let at = element.parentElement; at; at = at.parentElement) {
        const style = getComputedStyle(at);
        if (style.overflowX === 'visible' && style.overflowY === 'visible') continue;
        const clip = at.getBoundingClientRect();
        left = Math.max(left, clip.left);
        top = Math.max(top, clip.top);
        right = Math.min(right, clip.right);
        bottom = Math.min(bottom, clip.bottom);
      }
      right = Math.min(right, innerWidth);
      bottom = Math.min(bottom, innerHeight);
      left = Math.max(left, 0);
      top = Math.max(top, 0);
      const width = right - left;
      const height = bottom - top;
      return { left, top, right, bottom, width, height, whole: Math.abs(width - box.width) < 0.5 && Math.abs(height - box.height) < 0.5 };
    };
    const name = (element: Element) =>
      (element.getAttribute('aria-label') ?? element.textContent ?? element.tagName).trim().replace(/\s+/g, ' ').slice(0, 40) || element.tagName;
    const elements = [
      ...new Set(
        [...document.querySelectorAll(selector)].map((element) => (element.matches('input[type=radio], input[type=checkbox]') && element.closest('label')) || element),
      ),
    ].filter((element) => !hidden(element));
    const targets = elements.map((element) => ({ element, box: shown(element) })).filter(({ box }) => box.width > 0 && box.height > 0);
    // The splitters where two meet fail on their own (#1295): judged as what a target is near, not as targets.
    const judged = (target: (typeof targets)[number]) => !target.element.classList.contains('datum-splitter');
    const small = (box: { width: number; height: number }) => box.width < 24 || box.height < 24;
    const distance = (x: number, y: number, box: { left: number; top: number; right: number; bottom: number }) =>
      Math.hypot(Math.max(box.left - x, 0, x - box.right), Math.max(box.top - y, 0, y - box.bottom));
    const failing: string[] = [];
    for (const target of targets.filter(judged)) {
      const related = (other: (typeof targets)[number]) => other === target || other.element.contains(target.element) || target.element.contains(other.element);
      for (const other of targets.filter(judged)) {
        if (related(other)) continue;
        const width = Math.min(target.box.right, other.box.right) - Math.max(target.box.left, other.box.left);
        const height = Math.min(target.box.bottom, other.box.bottom) - Math.max(target.box.top, other.box.top);
        if (width > 0.5 && height > 0.5 && targets.indexOf(target) < targets.indexOf(other)) failing.push(`"${name(target.element)}" overlaps "${name(other.element)}"`);
      }
      if (!target.box.whole || !small(target.box)) continue;
      const x = (target.box.left + target.box.right) / 2;
      const y = (target.box.top + target.box.bottom) / 2;
      const hit = targets.find(
        (other) =>
          !related(other) &&
          (distance(x, y, other.box) < 12 ||
            (other.box.whole && small(other.box) && Math.hypot(x - (other.box.left + other.box.right) / 2, y - (other.box.top + other.box.bottom) / 2) < 24)),
      );
      if (hit) failing.push(`${Math.round(target.box.width)}×${Math.round(target.box.height)} "${name(target.element)}" reaches "${name(hit.element)}"`);
    }
    return failing;
  });
}

test('menu items, tree rows, list options and table rows are at least 24px high (WCAG 2.5.8, #1292)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /cl_sub_2/ }).click();
  await page.getByRole('button', { name: 'Problems (5)', exact: true }).click();
  await expect(page.getByRole('listbox').getByRole('option')).toHaveCount(5);
  let heights = await rowHeights(page);
  // The Case Explorer's and the Navigator's rows, the Problems list's options.
  expect(heights.treeitem.count).toBeGreaterThan(10);
  expect(heights.treeitem.lowest).toBeGreaterThanOrEqual(24);
  expect(heights.option.count).toBe(5);
  expect(heights.option.lowest).toBeGreaterThanOrEqual(24);

  await page.getByRole('tab', { name: 'Evidence', exact: true }).click();
  await expect(page.getByRole('grid', { name: 'Evidence' })).toBeVisible();
  heights = await rowHeights(page);
  expect(heights.row.count).toBeGreaterThan(1);
  expect(heights.row.lowest).toBeGreaterThanOrEqual(24);

  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'File' })).toBeVisible();
  heights = await rowHeights(page);
  expect(heights.menuitem.count).toBeGreaterThan(10);
  expect(heights.menuitem.lowest).toBeGreaterThanOrEqual(24);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu', { name: 'File' })).toBeHidden();

  // The canvas's menu, for the node chosen.
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('Shift+F10');
  await expect(page.getByRole('menu')).toBeVisible();
  heights = await rowHeights(page);
  expect(heights.menuitem.count).toBeGreaterThan(3);
  expect(heights.menuitem.lowest).toBeGreaterThanOrEqual(24);
});

test('every target in the panels, menus and dialogs is 24px or clear of its neighbours, the splitters aside (#1295)', async ({ page }) => {
  await opened(page);
  // A node whose Support has its (?) over the choice, and the Problems list.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /cl_sub_2/ }).click();
  await expect(page.getByTestId('element-support-tip')).toBeVisible();
  await page.getByRole('button', { name: 'Problems (5)', exact: true }).click();
  await expect(page.getByRole('listbox').getByRole('option')).toHaveCount(5);
  expect(await undersized(page), 'case open, Problems').toEqual([]);

  for (const tab of ['Evidence', 'Glossary', 'Review', 'Guidelines', 'Patterns']) {
    await page.getByRole('tab', { name: tab, exact: true }).click();
    await expect(page.getByRole('tab', { name: tab, exact: true })).toHaveAttribute('aria-selected', 'true');
    expect(await undersized(page), `the ${tab} tab`).toEqual([]);
  }

  // Element Properties of each kind of node in the sample.
  for (const id of ['cl_top', 'ctx_1', 'ar_1', 'cl_assumption_1', 'ev_1']) {
    await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(id) }).click();
    await expect.poll(async () => (await hook(page))?.selected ?? null).toBe(id);
    expect(await undersized(page), `Element Properties of ${id}`).toEqual([]);
  }

  // The canvas's menu.
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('Shift+F10');
  await expect(page.getByRole('menu')).toBeVisible();
  expect(await undersized(page), 'the canvas menu').toEqual([]);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toBeHidden();

  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'File' })).toBeVisible();
  expect(await undersized(page), 'the File menu').toEqual([]);
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'Export' })).toBeVisible();
  expect(await undersized(page), 'the Export submenu').toEqual([]);

  // Diagram as SVG…: Split's (?) between What to draw and the choice. (What
  // to draw wrapped onto two rows fails: lasrod/datum-ui#246.)
  await page.getByRole('menuitem', { name: 'Diagram as SVG…' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  expect(await undersized(page), 'Diagram as SVG…').toEqual([]);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toBeHidden();

  // Agents (MCP)…: radios each with a (?).
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: 'Agents (MCP)…' }).click();
  await expect(page.getByRole('dialog', { name: 'Agents (MCP)' })).toBeVisible();
  expect(await undersized(page), 'Agents (MCP)…').toEqual([]);
});
