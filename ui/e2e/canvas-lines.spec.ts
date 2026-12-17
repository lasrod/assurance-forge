// A row's line by keyboard (#1291, decided by the maintainer on 17 December
// 2026, option 1): Alt+↑ goes from the active node to the line that places
// its row, Alt+↓ back; the node's menu offers Select Line with Alt+↑ in its
// shortcut slot, never on a root; the line then answers the keys a selected
// line answers (Delete, Shift+F10), is named to a screen reader, and has
// the focus ring.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { middleOf } from './canvasPoint';

const require = createRequire(import.meta.url);
const AXE = require.resolve('axe-core/axe.min.js');

const CORE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const host = (page: Page) => page.locator('.af-canvas-host');
const menu = (page: Page) => page.getByRole('menu');
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, sample = CORE) {
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** The key of the line drawn into `to`, of kind `kind`, as the canvas selects it. */
async function lineInto(page: Page, to: string, kind = 'supportedBy') {
  const edge = (await hook(page)).diagram!.diagram.edges.find((each) => each.to === to && each.kind === kind)!;
  return `${edge.relationship} ${edge.from} ${edge.to}`;
}

/** The canvas's active item, as a screen reader meets it. */
async function activeItem(page: Page) {
  return host(page).evaluate((element) => {
    const id = element.getAttribute('aria-activedescendant');
    const item = id ? document.getElementById(id) : null;
    if (!item) return null;
    return {
      role: item.getAttribute('role'),
      name: item.getAttribute('aria-label'),
      level: Number(item.getAttribute('aria-level')),
      selected: item.getAttribute('aria-selected'),
      expanded: item.getAttribute('aria-expanded'),
      line: item.getAttribute('data-line'),
    };
  });
}

/** ↓ from the first row until `id`'s row is active. */
async function walkTo(page: Page, id: string) {
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 60 && (await hook(page)).active !== id; step += 1) await page.keyboard.press('ArrowDown');
  expect((await hook(page)).active).toBe(id);
}

async function rightClickNode(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const point = await middleOf(page, node.shape.rect, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  await expect(menu(page)).toBeVisible();
}

test('Alt+↑ goes from the active node to the line that places its row, named, with the ring; Alt+↓ goes back', async ({ page }) => {
  await opened(page);
  await expect(host(page)).toHaveAttribute('aria-keyshortcuts', /Alt\+ArrowUp Alt\+ArrowDown/);
  await walkTo(page, 'ar_1');
  const node = await activeItem(page);
  const nodeId = await host(page).getAttribute('aria-activedescendant');
  const line = await lineInto(page, 'ar_1');
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toBe(line);
  // The active descendant changes, so a screen reader is told the line.
  await expect(host(page)).not.toHaveAttribute('aria-activedescendant', nodeId!);
  // The line is the active descendant, at its node's level, and says what it joins.
  const item = await activeItem(page);
  expect(item).toMatchObject({ role: 'treeitem', level: node!.level, selected: 'true', expanded: null, line: '' });
  expect(item!.name).toBe('Supported by line, Goal cl_top to Strategy ar_1');
  // The ring is on the line, and the host stays focused.
  await expect.poll(async () => (await hook(page)).focus).toBe(line);
  await expect(host(page)).toHaveAttribute('data-ring', 'item');
  await expect(host(page)).toBeFocused();
  // Alt+↑ again: nothing further.
  await page.keyboard.press('Alt+ArrowUp');
  expect((await hook(page)).selected).toBe(line);
  // Alt+↓ goes back to the node; so does an arrow key, from its row.
  await page.keyboard.press('Alt+ArrowDown');
  await expect.poll(async () => (await hook(page)).selected).toBe('ar_1');
  await expect.poll(async () => (await hook(page)).focus).toBe('ar_1');
  await expect(host(page)).toHaveAttribute('aria-activedescendant', nodeId!);
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toBe(line);
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).active).not.toBe('ar_1');
  expect((await hook(page)).selected).not.toBe(line);
});

test('Alt+↑ on a root does nothing; on a reference row it goes to the second parent’s line', async ({ page }) => {
  await opened(page);
  await walkTo(page, 'cl_top');
  await page.keyboard.press('Alt+ArrowUp');
  await page.waitForTimeout(100);
  expect((await hook(page)).selected).toBe('cl_top');

  // C2 is context of G2 and G3: its row under G3 is a reference row.
  await opened(page, 'review-packets.sacm.xmi');
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 60; step += 1) {
    const active = (await hook(page)).active;
    if (active?.startsWith(' ') && active.endsWith(' C2')) break;
    await page.keyboard.press('ArrowDown');
  }
  const reference = (await hook(page)).active!;
  const parent = reference.trim().split(' ')[0]!;
  await page.keyboard.press('Alt+ArrowUp');
  const edge = (await hook(page)).diagram!.diagram.edges.find((each) => each.from === parent && each.to === 'C2')!;
  await expect.poll(async () => (await hook(page)).selected).toBe(`${edge.relationship} ${parent} C2`);
  expect((await activeItem(page))!.name).toMatch(/^In context of line, Goal \S+ to Context \S+/);
  // Alt+↓ back to the reference row, not to C2's own.
  await page.keyboard.press('Alt+ArrowDown');
  await expect.poll(async () => (await hook(page)).active).toBe(reference);
});

test('the node’s menu offers Select Line with Alt+↑ in its shortcut slot, but not on a root', async ({ page }) => {
  await opened(page);
  await rightClickNode(page, 'cl_top');
  await expect(menu(page).getByRole('menuitem', { name: 'Select Line' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);

  await rightClickNode(page, 'ar_1');
  const item = menu(page).getByRole('menuitem', { name: 'Select Line' });
  await expect(item).toHaveAccessibleDescription(/^(Alt\+↑|⌥↑)$/);
  await item.click();
  const line = await lineInto(page, 'ar_1');
  await expect.poll(async () => (await hook(page)).selected).toBe(line);
  // Chosen from the keyboard's menu, the line has the ring.
  await walkTo(page, 'cl_sub_1');
  await page.keyboard.press('Shift+F10');
  await expect(menu(page)).toBeVisible();
  // Chosen by keyboard: ↓ to it, then Enter.
  const choice = menu(page).getByRole('menuitem', { name: 'Select Line' });
  for (let step = 0; step < 20 && !(await choice.evaluate((element) => element === document.activeElement)); step += 1) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  const sub = await lineInto(page, 'cl_sub_1');
  await expect.poll(async () => (await hook(page)).selected).toBe(sub);
  await expect.poll(async () => (await hook(page)).focus).toBe(sub);
});

/**
 * Opens a case of two modules: in A, G1 supports G0 by i1; in B, G3 and
 * the relationships `lines`, each `[id, source, target]`.
 */
async function openAcross(page: Page, lines: readonly (readonly [string, string, string])[]) {
  const ns = 'xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001"';
  const claim = (id: string) => `<argumentElement xmi:type="sacm:Claim" xmi:id="${id}"><name content="${id.toUpperCase()}"/></argumentElement>`;
  const inference = (id: string, source: string, target: string) => `<argumentElement xmi:type="sacm:AssertedInference" xmi:id="${id}" source="${source}" target="${target}"/>`;
  const across = `<?xml version="1.0" encoding="UTF-8"?><sacm:AssuranceCasePackage ${ns} xmi:id="case"><name content="Across"/>
    <argumentPackage xmi:id="pa"><name content="A"/>${claim('g0')}${claim('g1')}${inference('i1', 'g1', 'g0')}</argumentPackage>
    <argumentPackage xmi:id="pb"><name content="B"/>${claim('g3')}${lines.map(([id, source, target]) => inference(id, source, target)).join('')}</argumentPackage>
  </sacm:AssuranceCasePackage>`;
  await page.getByTestId('open-file').setInputFiles({ name: 'across.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(across) });
  const explorer = page.getByRole('tree', { name: 'Case Explorer' });
  await expect(explorer.getByRole('treeitem', { name: /^Across/ })).toBeVisible();
  return explorer;
}

test('in a module’s diagram, a node drawn without its parent is a root there: its menu has no Select Line', async ({ page }) => {
  await opened(page);
  // G1 supports G0 in module A; G3, in module B, supports G1. B's diagram
  // draws G1, the end of G3's line, but not G0: G1's line in the case's
  // outline is not drawn there, and the canvas lists G1 as a root.
  const explorer = await openAcross(page, [['i3', 'g3', 'g1']]);
  const selectLine = () => menu(page).getByRole('menuitem', { name: 'Select Line' });
  const move = () => menu(page).getByRole('menuitem', { name: 'Move…', exact: true });
  // Module A: G1 is under G0 there, so its menu has Select Line.
  await explorer.getByRole('treeitem', { name: /^A\b/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pa');
  await rightClickNode(page, 'g1');
  await expect(selectLine()).toHaveCount(1);
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);
  // Module B: G1 is drawn, and G0 is not.
  await explorer.getByRole('treeitem', { name: /^B\b/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pb');
  const drawn = (await hook(page)).diagram!.diagram;
  expect(drawn.nodes.map((each) => each.id).sort(), 'setup').toEqual(['g1', 'g3']);
  expect(drawn.edges.map((each) => each.relationship), 'setup').toEqual(['i3']);
  // Asked from another node than the one selected.
  const g3 = drawn.nodes.find((each) => each.id === 'g3')!;
  const point = await middleOf(page, g3.shape.rect, 'g3');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('g3');
  await rightClickNode(page, 'g1');
  await expect(move()).toBeVisible();
  await expect(selectLine()).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);
  // From the keyboard too, G1 still selected.
  expect((await hook(page)).selected).toBe('g1');
  await host(page).focus();
  await page.keyboard.press('Shift+F10');
  await expect(move()).toBeVisible();
  await expect(selectLine()).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);
  // G3's line from G1 is drawn: its row is under G1's, so Alt+↑ reaches the
  // line, and its menu offers it.
  await walkTo(page, 'g3');
  expect((await activeItem(page))!.level).toBe(2);
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toBe('i3 g1 g3');
  await page.keyboard.press('Alt+ArrowDown');
  await expect.poll(async () => (await hook(page)).selected).toBe('g3');
  await page.keyboard.press('Shift+F10');
  await selectLine().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('i3 g1 g3');
});

test('in a module’s diagram, a line of another module between two nodes drawn there is not selected: it is not drawn', async ({ page }) => {
  await opened(page);
  // G3, in module B, supports G1 and G0, of module A: B's diagram draws all
  // three, and G3's lines, but not A's line from G0 to G1.
  const explorer = await openAcross(page, [
    ['i3', 'g3', 'g1'],
    ['i4', 'g3', 'g0'],
  ]);
  await explorer.getByRole('treeitem', { name: /^B\b/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pb');
  const drawn = (await hook(page)).diagram!.diagram;
  expect(drawn.nodes.map((each) => each.id).sort(), 'setup').toEqual(['g0', 'g1', 'g3']);
  expect(drawn.edges.map((each) => each.relationship).sort(), 'setup').toEqual(['i3', 'i4']);
  // G1's row is under G0, by a line not drawn here: Alt+↑ stays on G1.
  await walkTo(page, 'g1');
  await page.keyboard.press('Alt+ArrowUp');
  await page.waitForTimeout(100);
  expect((await hook(page)).selected).toBe('g1');
  await rightClickNode(page, 'g1');
  await expect(menu(page).getByRole('menuitem', { name: 'Move…', exact: true })).toBeVisible();
  await expect(menu(page).getByRole('menuitem', { name: 'Select Line' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);
  // G3's lines are drawn: Alt+↑ selects the one of its row.
  await walkTo(page, 'g3');
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toMatch(/^i[34] g[01] g3$/);
});

test('in a module’s diagram, a line removed whose premise is drawn only as its end selects its conclusion', async ({ page }) => {
  await opened(page);
  // G1, of module A, supports G3, of module B, by B's i5: B's diagram draws
  // G1 only as the end of i5.
  const explorer = await openAcross(page, [['i5', 'g1', 'g3']]);
  await explorer.getByRole('treeitem', { name: /^B\b/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pb');
  const drawn = (await hook(page)).diagram!.diagram;
  expect(drawn.nodes.map((each) => each.id).sort(), 'setup').toEqual(['g1', 'g3']);
  const line = 'i5 g3 g1';
  // Alt+↑ from the row of G1 that i5 places.
  await host(page).focus();
  await page.keyboard.press('Home');
  for (let step = 0; step < 10 && (await hook(page)).selected !== line; step += 1) {
    if ((await hook(page)).selected === 'g1') await page.keyboard.press('Alt+ArrowUp');
    if ((await hook(page)).selected !== line) await page.keyboard.press('ArrowDown');
  }
  await expect.poll(async () => (await hook(page)).selected, 'setup').toBe(line);
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.map((each) => each.id)).toEqual(['g3']);
  // G1 is gone from this diagram: G3, the line's other end, is selected,
  // and is the canvas's active item, so the focus never falls to nothing.
  await expect.poll(async () => (await hook(page)).selected).toBe('g3');
  await expect.poll(async () => (await hook(page)).active).toBe('g3');
  await expect(host(page)).toBeFocused();
});

test('on a line, Shift+F10 opens the line’s menu and Delete removes it, the node it placed then selected', async ({ page }) => {
  await opened(page);
  await walkTo(page, 'cl_assumption_1');
  await page.keyboard.press('Alt+ArrowUp');
  const line = await lineInto(page, 'cl_assumption_1');
  await expect.poll(async () => (await hook(page)).selected).toBe(line);
  await page.keyboard.press('Shift+F10');
  await expect(menu(page).getByRole('menuitem', { name: 'Remove Line' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu(page)).toHaveCount(0);
  await expect(host(page)).toBeFocused();
  await expect.poll(async () => (await hook(page)).selected).toBe(line);

  await page.keyboard.press('Delete');
  await expect(status(page)).toHaveText(/^Line from cl_sub_1 to cl_assumption_1 removed\./);
  await expect.poll(async () => (await hook(page)).diagram!.diagram.edges.some((edge) => edge.to === 'cl_assumption_1')).toBe(false);
  // The node it placed is selected, so the focus never falls to nothing.
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_assumption_1');
  await expect(host(page)).toBeFocused();
});

test('Enter on a line goes into its relationship’s details', async ({ page }) => {
  await opened(page);
  await walkTo(page, 'ar_1');
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toBe(await lineInto(page, 'ar_1'));
  await page.waitForTimeout(300);
  await page.keyboard.press('Enter');
  await expect.poll(() => page.evaluate(() => document.activeElement?.closest('[data-testid="relationship-properties"]') !== null)).toBe(true);
});

test('axe finds nothing on the canvas with a line active', async ({ page }) => {
  await opened(page);
  await walkTo(page, 'ar_1');
  await page.keyboard.press('Alt+ArrowUp');
  await expect.poll(async () => (await hook(page)).focus).toBe(await lineInto(page, 'ar_1'));
  await page.addScriptTag({ path: AXE });
  const violations = await page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: string, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const result = await axe.run('.af-canvas-host', { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
  expect(violations).toEqual([]);
});
