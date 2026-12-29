// The Argument Navigator brings the selected node's row into view when the
// selection is made elsewhere (#813): a module opened with an element
// selected, a Problems row, a node chosen on the canvas. A row out of view is
// scrolled in no further than it must be, to the nearer edge; a row in view
// leaves the scroll where it is. The Navigator lists the whole case, so its
// rows stay as they are while modules are shown.

import { expect, test, type Page } from '@playwright/test';

/** The sensing module argued over 80 channels: its last channel's row is far below the first (make_large_module.py). */
const LARGE = 'modular-large.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const problems = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');

async function opened(page: Page) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${LARGE}&lang=en&theme=light`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Shows a module from its Case Explorer row: nothing is selected then. */
async function showModule(page: Page, name: RegExp, id: string) {
  await explorer(page).getByRole('treeitem', { name }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe(id);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  expect((await hook(page)).selected).toBeNull();
}

type Placement = { scrollTop: number; scrollMax: number; boxTop: number; boxBottom: number; clear: number; rowTop: number; rowBottom: number };

/**
 * The Navigator's scroll box, the nearest of the tree's ancestors that
 * scrolls, and `value`'s row in it: the box's inside and the row, in page
 * px. `clear` is what a row scrolled to keeps from the edge, for its focus
 * ring (datum-ui#386). With `scrollTop`, the box is scrolled there first, as
 * by the user.
 */
function placement(page: Page, value: string, scrollTop?: number): Promise<Placement> {
  return page.evaluate(
    ({ value, scrollTop }) => {
      const tree = document.querySelector('[role="tree"][aria-label="Argument Navigator"]')!;
      let box = tree.parentElement!;
      while (!['auto', 'scroll'].includes(getComputedStyle(box).overflowY)) box = box.parentElement!;
      if (scrollTop !== undefined) box.scrollTop = scrollTop;
      const row = tree.querySelector(`[role="treeitem"][data-value="${CSS.escape(value)}"]`)!.getBoundingClientRect();
      const inside = box.getBoundingClientRect().top + box.clientTop;
      return {
        scrollTop: box.scrollTop,
        scrollMax: box.scrollHeight - box.clientHeight,
        boxTop: inside,
        boxBottom: inside + box.clientHeight,
        clear: parseFloat(getComputedStyle(box).scrollPaddingBlockEnd) || 0,
        rowTop: row.top,
        rowBottom: row.bottom,
      };
    },
    { value, scrollTop },
  );
}

const wholly = (at: Placement) => at.rowTop >= at.boxTop - 0.5 && at.rowBottom <= at.boxBottom + 0.5;

/** Scrolls the Navigator so that `value`'s row is in view, a third of the way down, and not at either end. */
async function scrollToMiddle(page: Page, value: string): Promise<Placement> {
  const at = await placement(page, value);
  const third = Math.round(at.scrollTop + at.rowTop - at.boxTop - (at.boxBottom - at.boxTop) / 3);
  const moved = await placement(page, value, third);
  expect(moved.scrollTop).toBe(third);
  expect(moved.scrollTop).toBeGreaterThan(0);
  expect(moved.scrollTop).toBeLessThan(moved.scrollMax);
  expect(wholly(moved)).toBe(true);
  return moved;
}

/** `value`'s row is out of view below, with the Navigator scrolled to its top. */
async function outOfViewBelow(page: Page, value: string) {
  const at = await placement(page, value, 0);
  expect(at.scrollTop).toBe(0);
  expect(at.rowTop).toBeGreaterThan(at.boxBottom);
}

/** `value` is selected, and its row was left where it was in view. */
async function expectLeft(page: Page, value: string, before: Placement) {
  await expect.poll(async () => (await hook(page)).selected).toBe(value);
  await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { selected: true })).toHaveAttribute('data-value', value);
  // Brought in, it would have been by now: a frame or two after the selection.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const after = await placement(page, value);
  expect(after.scrollTop).toBe(before.scrollTop);
  expect(wholly(after)).toBe(true);
}

/** `value` is selected, and its row, out of view below before, is scrolled in to the box's lower edge and no further. */
async function expectBroughtIn(page: Page, value: string) {
  await expect.poll(async () => (await hook(page)).selected).toBe(value);
  await expect.poll(async () => wholly(await placement(page, value))).toBe(true);
  const at = await placement(page, value);
  expect(at.scrollTop).toBeGreaterThan(0);
  expect(Math.abs(at.rowBottom + at.clear - at.boxBottom)).toBeLessThan(1.5);
}

/** A node's centre on the page, from the diagram as drawn. */
async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const bounds = diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = viewport!;
  return { x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY };
}

/** Clicks an away element's module, which opens the module that holds the element it cites. */
async function clickAwayModule(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const symbol = diagram!.diagram.nodes.find((node) => node.id === id)!.away!.symbol;
  const view = viewport!;
  await page.mouse.click(box.x + (symbol.x + symbol.width / 2) * view.scale + view.offsetX, box.y + (symbol.y + symbol.height / 2) * view.scale + view.offsetY);
}

test("a module opened from an away goal brings the element it cites into the Navigator's view", async ({ page }) => {
  await opened(page);
  // In view: left where it is.
  await showModule(page, /^Vehicle Argument/, 'pkg_vehicle');
  const before = await scrollToMiddle(page, 's_G180');
  await clickAwayModule(page, 'v_away_last');
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_sensing');
  await expectLeft(page, 's_G180', before);
  // Out of view: brought in.
  await showModule(page, /^Vehicle Argument/, 'pkg_vehicle');
  await outOfViewBelow(page, 's_G180');
  await clickAwayModule(page, 'v_away_last');
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_sensing');
  await expectBroughtIn(page, 's_G180');
});

test("a Problems row brings its node into the Navigator's view", async ({ page }) => {
  await opened(page);
  await showModule(page, /^Sensing Argument/, 'pkg_sensing');
  await page.getByTestId('problem-counts').click();
  // In view: left where it is.
  const before = await scrollToMiddle(page, 's_G2');
  await problems(page).filter({ hasText: 'Goal [Sensing]G2 is supported directly' }).click();
  await expectLeft(page, 's_G2', before);
  // Out of view, and in another module: brought in.
  await outOfViewBelow(page, 'b_Sn1');
  await problems(page).filter({ hasText: 'Solution [Braking]Sn1 has no location' }).click();
  await expectBroughtIn(page, 'b_Sn1');
});

test("a node chosen on the canvas brings its row into the Navigator's view", async ({ page }) => {
  await opened(page);
  await showModule(page, /^Sensing Argument/, 'pkg_sensing');
  // Out of view: brought in. The module's fit draws channels 29 to 52.
  await outOfViewBelow(page, 's_G150');
  const far = await nodeCentre(page, 's_G150');
  await page.mouse.click(far.x, far.y);
  await expectBroughtIn(page, 's_G150');
  // In view, as the rows above it now are: left where it is.
  const before = await placement(page, 's_G140');
  expect(wholly(before)).toBe(true);
  expect(before.rowTop).toBeGreaterThan(before.boxTop);
  const near = await nodeCentre(page, 's_G140');
  await page.mouse.click(near.x, near.y);
  await expectLeft(page, 's_G140', before);
});

test("a node's menu opened on the canvas stays open, and its row is brought in once the menu closes", async ({ page }) => {
  await opened(page);
  await showModule(page, /^Sensing Argument/, 'pkg_sensing');
  await outOfViewBelow(page, 's_G150');
  const far = await nodeCentre(page, 's_G150');
  await page.mouse.click(far.x, far.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  await expect.poll(async () => (await hook(page)).selected).toBe('s_G150');
  // A scroll anywhere would have closed it by now.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await expect(menu).toBeVisible();
  expect((await placement(page, 's_G150')).scrollTop).toBe(0);
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await expectBroughtIn(page, 's_G150');
});

test('a row chosen in the Navigator is left where it was chosen, one another module draws too', async ({ page }) => {
  await opened(page);
  await showModule(page, /^Sensing Argument/, 'pkg_sensing');
  // The last row in view, cut by the box's lower edge: the first leaf that
  // reaches past it, which one depends on the rows' height (#1292), scrolled
  // until half of it shows (a press on a sliver of a row lands on its border
  // in Firefox).
  await placement(page, 's_G115', 0);
  const { last, half } = await page.evaluate(() => {
    const tree = document.querySelector('[role="tree"][aria-label="Argument Navigator"]')!;
    let box = tree.parentElement!;
    while (!['auto', 'scroll'].includes(getComputedStyle(box).overflowY)) box = box.parentElement!;
    const bottom = box.getBoundingClientRect().top + box.clientTop + box.clientHeight;
    const leaf = [...tree.querySelectorAll('[role="treeitem"]:not([aria-expanded])')].find((each) => each.getBoundingClientRect().bottom > bottom)!;
    const row = leaf.getBoundingClientRect();
    return { last: leaf.getAttribute('data-value')!, half: Math.max(0, Math.round(row.top + row.height / 2 - bottom)) };
  });
  const at = await placement(page, last, half);
  expect(at.rowTop).toBeLessThan(at.boxBottom);
  expect(at.rowBottom).toBeGreaterThan(at.boxBottom);
  const row = page.getByRole('tree', { name: 'Argument Navigator' }).locator(`[role="treeitem"][data-value="${last}"]`);
  const shown = (await row.boundingBox())!;
  await page.mouse.click(shown.x + 40, (at.rowTop + at.boxBottom) / 2);
  await expect.poll(async () => (await hook(page)).selected).toBe(last);
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  expect((await placement(page, last)).scrollTop).toBe(at.scrollTop);
  // A node another module draws: the whole case is shown for it, which
  // clears the selection before selecting it.
  const before = await placement(page, 'b_Sn1');
  const cut = Math.round(before.scrollTop + before.rowTop - before.boxBottom + (before.rowBottom - before.rowTop) / 2);
  const shownCut = await placement(page, 'b_Sn1', cut);
  expect(shownCut.rowTop).toBeLessThan(shownCut.boxBottom);
  expect(shownCut.rowBottom).toBeGreaterThan(shownCut.boxBottom);
  await page.mouse.click(shown.x + 40, shownCut.boxBottom - 4);
  await expect.poll(async () => (await hook(page)).diagram?.package ?? 'whole').toBe('whole');
  await expect.poll(async () => (await hook(page)).selected).toBe('b_Sn1');
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  expect((await placement(page, 'b_Sn1')).scrollTop).toBe(shownCut.scrollTop);
});
