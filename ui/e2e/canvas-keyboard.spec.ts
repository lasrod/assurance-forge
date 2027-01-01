// The diagram canvas by keyboard and screen reader (#1293, decided by the
// maintainer on 17 December 2026): the canvas's host is a tree of the
// outline's rows, the Navigator's, with its active row as the active
// descendant; the Tree's keys move over them, the selection following;
// Enter goes to Element Properties; a key held moves the selection at once
// and Element Properties reads once it rests; Delete on a reference row
// removes the node; the active node has DATUM's focus ring.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { middleOf } from './canvasPoint';

const require = createRequire(import.meta.url);
const AXE = require.resolve('axe-core/axe.min.js');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const host = (page: Page) => page.locator('.af-canvas-host');
const navigator = (page: Page) => page.getByRole('tree', { name: 'Argument Navigator' });

async function opened(page: Page, sample = 'sacm_example_core_argument.sacm.xmi') {
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** The Navigator's rows, in order: each one's tree value, and the words a screen reader reads for it. */
async function navigatorRows(page: Page) {
  return navigator(page)
    .getByRole('treeitem')
    .evaluateAll((rows) => rows.map((row) => ({ value: row.getAttribute('data-value')!, level: Number(row.getAttribute('aria-level')) })));
}

/** The canvas's active item, as a screen reader meets it: the host's active descendant. */
async function activeItem(page: Page) {
  return host(page).evaluate((element) => {
    const id = element.getAttribute('aria-activedescendant');
    const item = id ? document.getElementById(id) : null;
    if (!item) return null;
    return {
      role: item.getAttribute('role'),
      name: item.getAttribute('aria-label'),
      level: Number(item.getAttribute('aria-level')),
      position: Number(item.getAttribute('aria-posinset')),
      of: Number(item.getAttribute('aria-setsize')),
      selected: item.getAttribute('aria-selected'),
      expanded: item.getAttribute('aria-expanded'),
      key: item.getAttribute('data-key'),
    };
  });
}

/**
 * The words `said`, as a browser computes a name from the Navigator's row,
 * whose parts are separate elements: spaces may come between the parts.
 */
const sameWords = (said: string) =>
  new RegExp(`^${said.split(/\s+|(?=,)/).map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('\\s*')}$`);

async function clickNode(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const point = await middleOf(page, node.shape.rect, id);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

test('the canvas is a tree of the argument’s rows, its active node named as the Navigator names its row', async ({ page }) => {
  await opened(page);
  await expect(host(page)).toHaveAttribute('role', 'tree');
  await expect(host(page)).toHaveAccessibleName('GSN diagram');
  await expect(page.locator('canvas.af-canvas')).toHaveAttribute('aria-hidden', 'true');
  await expect(host(page)).toHaveAttribute('aria-keyshortcuts', 'Alt+ArrowUp Alt+ArrowDown Enter Plus - Shift+1 Shift+2 Shift+0 Escape Shift+F10 ContextMenu Delete Backspace');
  await host(page).focus();
  // Nothing selected: no active item yet; ↓ goes to the first row.
  await expect(host(page)).not.toHaveAttribute('aria-activedescendant');
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  const first = await activeItem(page);
  expect(first).toMatchObject({ role: 'treeitem', level: 1, position: 1, of: 1, selected: 'true', expanded: 'true', key: 'cl_top' });
  // The words the Navigator's row is read as.
  const row = navigator(page).locator('[data-value="cl_top"]');
  const said = first!.name!;
  expect(said).toMatch(/Goal cl_top/);
  await expect(row).toHaveAccessibleName(sameWords(said));
  // A row with problems says them, as the Navigator does.
  await page.keyboard.press('End');
  await expect.poll(async () => (await activeItem(page))?.key).toBe('ev_2');
  await expect(navigator(page).locator('[data-value="ev_2"]')).toHaveAccessibleName(sameWords((await activeItem(page))!.name!));
});

test('the arrow keys walk the rows in the Navigator’s order, ← to the parent, → to the first child, Home and End', async ({ page }) => {
  await opened(page);
  const rows = await navigatorRows(page);
  await host(page).focus();
  await page.keyboard.press('Home');
  // ↓ through every row, as the Navigator lists them; the Navigator's row follows.
  for (const [index, row] of rows.entries()) {
    if (index > 0) await page.keyboard.press('ArrowDown');
    await expect.poll(async () => (await hook(page)).active).toBe(row.value);
    expect((await activeItem(page))?.level).toBe(row.level);
  }
  await expect(navigator(page).locator(`[data-value="${rows.at(-1)!.value}"]`)).toHaveAttribute('aria-selected', 'true');
  // Past the last row, nothing.
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).active).toBe(rows.at(-1)!.value);
  // ← to its parent: the nearest row above at a level less.
  const last = rows.length - 1;
  const parent = rows.slice(0, last).findLast((row) => row.level < rows[last]!.level)!;
  await page.keyboard.press('ArrowLeft');
  await expect.poll(async () => (await hook(page)).active).toBe(parent.value);
  // → to its first child.
  await page.keyboard.press('ArrowRight');
  await expect.poll(async () => (await hook(page)).active).toBe(rows[rows.indexOf(parent) + 1]!.value);
  await page.keyboard.press('Home');
  await expect.poll(async () => (await hook(page)).active).toBe(rows[0]!.value);
  // ↑ from the first row and ← from a root: nothing.
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowLeft');
  await expect.poll(async () => (await hook(page)).active).toBe(rows[0]!.value);
  await page.keyboard.press('End');
  await expect.poll(async () => (await hook(page)).active).toBe(rows[last]!.value);
  // The view keeps the active node in sight.
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((each) => each.id === rows[last]!.value)!;
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const view = state.viewport!;
  expect(node.bounds.x * view.scale + view.offsetX).toBeGreaterThanOrEqual(-1);
  expect((node.bounds.x + node.bounds.width) * view.scale + view.offsetX).toBeLessThanOrEqual(box.width + 1);
});

test('typing a row’s first letters goes to it; + and − still zoom', async ({ page }) => {
  await opened(page);
  await clickNode(page, 'cl_top');
  // BrakeFMEAReference is ev_1's name.
  await page.keyboard.press('b');
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_1');
  await page.waitForTimeout(600);
  // An identifier: ar_1.
  await page.keyboard.type('ar');
  await expect.poll(async () => (await hook(page)).selected).toBe('ar_1');
  const before = (await hook(page)).viewport!.scale;
  await page.keyboard.press('+');
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeGreaterThan(before);
  expect((await hook(page)).selected).toBe('ar_1');
});

test('the active node’s focus ring shows after a key, not after a click alone', async ({ page }) => {
  await opened(page);
  await clickNode(page, 'cl_sub_1');
  expect((await hook(page)).focus).toBeNull();
  await expect(host(page)).not.toHaveAttribute('data-ring');
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).focus).toBe((await hook(page)).selected);
  await expect(host(page)).toHaveAttribute('data-ring', 'item');
  // A click takes the ring away; the focus leaving takes it too.
  await clickNode(page, 'cl_top');
  await expect.poll(async () => (await hook(page)).focus).toBeNull();
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).focus).not.toBeNull();
  await page.keyboard.press('Tab');
  await expect.poll(async () => (await hook(page)).focus).toBeNull();
});

test('with the active node out of view, the ring is at the canvas’s edge, so the focus is never unseen', async ({ page }) => {
  await opened(page);
  await host(page).focus();
  await page.keyboard.press('Home');
  await page.keyboard.press('End');
  await expect(host(page)).toHaveAttribute('data-ring', 'item');
  const outline = () => host(page).evaluate((element) => getComputedStyle(element).outlineStyle);
  expect(await outline()).toBe('none');
  // + zooms about the centre until the last node has left the view.
  for (let step = 0; step < 12 && (await host(page).getAttribute('data-ring')) === 'item'; step += 1) await page.keyboard.press('+');
  await expect(host(page)).toHaveAttribute('data-ring', 'edge');
  expect(await outline()).toBe('solid');
  // The active item, out of view, scrolls nothing: the canvas stays where clicks land.
  const scrolled = await host(page).evaluate((element) => {
    document.getElementById(element.getAttribute('aria-activedescendant')!)!.scrollIntoView();
    element.scrollTop = 500;
    element.scrollLeft = 500;
    return { top: element.scrollTop, left: element.scrollLeft };
  });
  expect(scrolled).toEqual({ top: 0, left: 0 });
  // ↓ brings a node back into view, and the ring to it.
  await page.keyboard.press('Home');
  await expect(host(page)).toHaveAttribute('data-ring', 'item');
});

test('Enter takes the focus to the first field of the active node’s Element Properties', async ({ page }) => {
  await opened(page);
  await host(page).focus();
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowDown');
  const selected = (await hook(page)).selected!;
  // Pressed straight away, while the selection's details are still read.
  await page.keyboard.press('Enter');
  const panel = page.getByTestId('element-properties');
  const first = panel.locator('input:not([disabled]):not([type="hidden"]), textarea:not([disabled]), select:not([disabled])').first();
  await expect(first).toBeFocused();
  await expect(page.getByTestId('element-identifier')).toHaveValue(selected);
  // And once they are shown: after a pause, and again on the same node.
  await host(page).focus();
  await page.keyboard.press('ArrowDown');
  const next = (await hook(page)).selected!;
  await expect(page.getByTestId('element-identifier')).toHaveValue(next);
  await page.waitForTimeout(300);
  await page.keyboard.press('Enter');
  await expect(first).toBeFocused();
  await host(page).focus();
  await page.keyboard.press('Enter');
  await expect(first).toBeFocused();
  // After a click.
  await clickNode(page, 'cl_top');
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
  await page.waitForTimeout(300);
  await page.keyboard.press('Enter');
  await expect(first).toBeFocused();
});

test('a double-click on a node does what Enter does; on the empty canvas, nothing (#1449)', async ({ page }) => {
  await opened(page);
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === 'cl_top')!;
  const point = await middleOf(page, node.shape.rect, 'cl_top');
  await page.mouse.dblclick(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  const first = page.getByTestId('element-properties').locator('input:not([disabled]):not([type="hidden"]), textarea:not([disabled]), select:not([disabled])').first();
  await expect(first).toBeFocused();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
  // The empty canvas: nothing selected, the focus not taken from the canvas.
  const box = (await host(page).boundingBox())!;
  await page.mouse.dblclick(box.x + 8, box.y + box.height - 8);
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  await expect(page.getByTestId('element-properties')).toHaveCount(0);
});

test('holding ↓ moves the selection at each step; Element Properties reads the node once the key has rested', async ({ page }) => {
  await page.clock.install();
  await opened(page);
  await clickNode(page, 'cl_top');
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
  // A gap of 600 ms means a lost keyup (#1293). Time spent waiting for
  // the test runner between repeats must not look like that gap.
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 2_000);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  const rows = await navigatorRows(page);
  // The key down, and repeating, as a held key does.
  for (let step = 1; step <= 4; step += 1) {
    await page.keyboard.down('ArrowDown');
    await page.clock.runFor(125);
    await expect.poll(async () => (await hook(page)).selected).toBe(rows[step]!.value);
  }
  // Still held: no element read since.
  await page.clock.runFor(250);
  const held = await page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'element').length);
  expect(held).toBe(0);
  await expect(page.getByTestId('element-properties')).toHaveAttribute('aria-busy', 'true');
  await page.keyboard.up('ArrowDown');
  await page.clock.runFor(100);
  await page.clock.resume();
  await expect(page.getByTestId('element-identifier')).toHaveValue(rows[4]!.value);
  const read = await page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((call) => call.method === 'element').length);
  expect(read).toBe(1);
});

test('Delete on a reference row removes the node, as from its own row (#1293)', async ({ page }) => {
  // C2 is context of G2 and G3: its own row, and a reference row under G3.
  await opened(page, 'review-packets.sacm.xmi');
  const reference = (await navigatorRows(page)).find((row) => row.value.startsWith(' ') && row.value.endsWith(' C2'))!;
  expect(reference).toBeDefined();
  await host(page).focus();
  await page.keyboard.press('Home');
  // ↓ until the reference row is active.
  for (let step = 0; step < 40 && (await hook(page)).active !== reference.value; step += 1) await page.keyboard.press('ArrowDown');
  expect((await hook(page)).active).toBe(reference.value);
  expect((await hook(page)).selected).toBe('C2');
  expect((await activeItem(page))?.name).toContain('(also here)');
  // Held: the key's repeats remove nothing more.
  await page.keyboard.down('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  expect((await hook(page)).diagram!.diagram.nodes.some((node) => node.id === 'C2')).toBe(false);
  // The parent the row was under is selected, where the user was.
  const under = reference.value.trim().split(' ')[0]!;
  await expect.poll(async () => (await hook(page)).selected).toBe(under);
  await page.keyboard.down('Delete');
  await page.keyboard.down('Delete');
  await page.keyboard.up('Delete');
  // An edit would be shown within this; none is asked for.
  await page.waitForTimeout(500);
  expect((await hook(page)).revision).toBe(2);
  expect((await hook(page)).diagram!.diagram.nodes.some((node) => node.id === under)).toBe(true);
  // The focus stays on the canvas.
  await expect(host(page)).toBeFocused();
});

test('a node selected elsewhere starts at its own row, not at a copy the canvas chose before', async ({ page }) => {
  // C2 is context of G2 and G3: its own row, and a reference row under G3.
  await opened(page, 'review-packets.sacm.xmi');
  const reference = (await navigatorRows(page)).find((row) => row.value.startsWith(' ') && row.value.endsWith(' C2'))!;
  expect(reference).toBeDefined();
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 40 && (await hook(page)).active !== reference.value; step += 1) await page.keyboard.press('ArrowDown');
  expect((await hook(page)).active).toBe(reference.value);
  // Another node, then C2, chosen in the Navigator.
  await navigator(page).locator('[data-value="G2"]').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G2');
  await navigator(page).locator('[data-value="C2"]').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('C2');
  await host(page).focus();
  expect((await hook(page)).active).toBe('C2');
  expect((await activeItem(page))?.name).not.toContain('(also here)');
});

test('a row chosen in the Navigator is the canvas’s active row, its own or a copy, though the node is the same', async ({ page }) => {
  // C2 is context of G2 and G3: its own row, and a reference row under G3.
  await opened(page, 'review-packets.sacm.xmi');
  const reference = (await navigatorRows(page)).find((row) => row.value.startsWith(' ') && row.value.endsWith(' C2'))!;
  expect(reference).toBeDefined();
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 40 && (await hook(page)).active !== reference.value; step += 1) await page.keyboard.press('ArrowDown');
  expect((await hook(page)).active).toBe(reference.value);
  // C2's own row, with C2 still selected.
  await navigator(page).locator('[data-value="C2"]').click();
  await expect.poll(async () => (await hook(page)).active).toBe('C2');
  expect((await hook(page)).selected).toBe('C2');
  // And back to the copy, chosen in the Navigator.
  await navigator(page).locator(`[data-value="${reference.value}"]`).click();
  await expect.poll(async () => (await hook(page)).active).toBe(reference.value);
  await host(page).focus();
  expect((await activeItem(page))?.name).toContain('(also here)');
});

test('with a line selected, the keys act from its row, not from the first row', async ({ page }) => {
  await opened(page);
  const state = await hook(page);
  const rows = (await navigatorRows(page)).map((row) => row.value);
  // A support line whose parent is not the first row and whose child is not
  // the last, so a jump to the top, or no move, would show.
  const edge = state.diagram!.diagram.edges
    .filter((each) => each.kind === 'supportedBy' && each.from !== rows[0] && rows.indexOf(each.to) < rows.length - 1)
    .at(-1)!;
  const child = rows.indexOf(edge.to);
  expect(child).toBeGreaterThan(0);
  const select = async () => {
    const box = (await page.locator('.af-canvas-host canvas').boundingBox())!;
    const view = (await hook(page)).viewport!;
    const [a, b] = edge.points;
    await page.mouse.click(box.x + ((a!.x + b!.x) / 2) * view.scale + view.offsetX, box.y + ((a!.y + b!.y) / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(`${edge.relationship} ${edge.from} ${edge.to}`);
  };
  // ↓ goes to the row after the line's child, as from the child's row.
  await select();
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).selected).toBe(rows[child + 1]);
  // ← goes to the line's parent.
  await select();
  await page.keyboard.press('ArrowLeft');
  await expect.poll(async () => (await hook(page)).selected).toBe(edge.from);
});

test('in the architecture view a module’s symbol is named and typed to by its drawn name, not its SACM id', async ({ page }) => {
  // A case of several modules opens on its architecture view (#1304).
  await opened(page, 'architecture.sacm.xmi');
  await expect(host(page)).toHaveAttribute('aria-label', 'GSN architecture view');
  const drawn = (id: string) =>
    hook(page).then((state) =>
      state.diagram!.diagram.nodes.find((node) => node.id === id)!.text.map((line) => line.text.trim()).filter((line) => line !== '').join(' '),
    );
  const vehicle = await drawn('pkg_vehicle');
  expect(vehicle).not.toBe('');
  await host(page).focus();
  await page.keyboard.press('Home');
  await expect.poll(async () => (await hook(page)).active).toBe('pkg_vehicle');
  const name = (await activeItem(page))!.name!;
  expect(name.startsWith(`${vehicle}, `)).toBe(true);
  expect(name).not.toContain('pkg_vehicle');
  // Typing the start of another symbol's drawn name goes to it.
  const braking = await drawn('pkg_braking');
  await page.waitForTimeout(600);
  await page.keyboard.type(braking.slice(0, 4));
  await expect.poll(async () => (await hook(page)).active).toBe('pkg_braking');
});

test('axe finds nothing on the canvas with a node active', async ({ page }) => {
  await opened(page);
  await host(page).focus();
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowDown');
  await page.addScriptTag({ path: AXE });
  const violations = await page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: string, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const result = await axe.run('.af-canvas-host', { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
  expect(violations).toEqual([]);
});
