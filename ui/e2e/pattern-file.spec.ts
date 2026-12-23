// A pattern file and the case editor (pattern templates plan, T1: TP2, TP3,
// TP19, TP20; R24, W64 and W65 of the mapping record). File ▸ New pattern…
// asks for the pattern's name, identifier and version and opens a pattern,
// which the window says it is; the pattern editor offers the uninstantiated
// mark, the balls and the label. A case offers only their removal.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';
import { asPattern } from './patternFile';
import { copies } from './recovery-copies';
import { middle, toPage } from './canvasPoint';
import { wait } from './waits';

const PATTERN = 'pattern.sacm.xmi';
const PATTERN_FILE = 'pattern-file.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const mode = (page: Page) => page.getByTestId('pattern-mode');
const revision = async (page: Page) => (await hook(page))?.revision;
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? { nodes: diagram.diagram.nodes.length, edges: diagram.diagram.edges.length } : null;
};

async function opened(page: Page, sample: string, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function nodeCentre(page: Page, id: string) {
  const state = await hook(page);
  return toPage(page, middle(state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect));
}

/** A point on the last segment of the line `relationship` draws into `to`. */
async function onLine(page: Page, relationship: string, to: string) {
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points.slice(-2);
  const point = { x: a.x + (b.x - a.x) / 3, y: a.y + (b.y - a.y) / 3 };
  return toPage(page, point);
}

async function nodeMenu(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu').first();
  await expect(menu).toBeVisible();
  return menu;
}

async function lineMenu(page: Page, relationship: string, to: string) {
  const at = await onLine(page, relationship, to);
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu', { name: 'Line' });
  await expect(menu).toBeVisible();
  return menu;
}

async function closeMenus(page: Page) {
  while ((await page.getByRole('menu').count()) > 0) await page.keyboard.press('Escape');
}

/** The ball the line into `to` carries, as drawn. */
async function ball(page: Page, to: string) {
  const { diagram } = await hook(page);
  const edge = diagram!.diagram.edges.find((candidate) => candidate.to === to && candidate.multiplicity !== null);
  return edge?.multiplicity ? { kind: edge.multiplicity.kind, label: edge.multiplicity.label?.text ?? null } : null;
}

async function marked(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.id === id)!.decorators.some((decorator) => decorator.type === 'uninstantiated');
}

test('File ▸ New Pattern… asks for the name, identifier and version, and opens a pattern the window names', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'New Pattern…' }).click();
  const dialog = page.getByRole('dialog', { name: 'New pattern' });
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId('pattern-name')).toHaveValue('New pattern');
  await expect(page.getByTestId('pattern-identifier')).toHaveValue('new-pattern');
  await expect(page.getByTestId('pattern-version')).toHaveValue('0.1');
  // The identifier follows the name until one is typed.
  await page.getByTestId('pattern-name').fill('Argument over each hazard');
  await expect(page.getByTestId('pattern-identifier')).toHaveValue('argument-over-each-hazard');
  await page.getByTestId('pattern-version').fill('');
  await expect(page.getByTestId('pattern-confirm')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('pattern-confirm')).toHaveAccessibleDescription('Enter a version');
  // No sentence under a field (DP1 to DP3): the version's format is its
  // placeholder, the identifier's purpose behind a (?).
  await expect(page.getByTestId('pattern-version')).toHaveAttribute('placeholder', '1.0');
  await expect(dialog.locator('.datum-field-message')).toHaveCount(0);
  const identifierTip = dialog.getByTestId('pattern-identifier-tip');
  await identifierTip.getByRole('button', { name: 'About Identifier' }).click();
  await expect(await toggletipSaid(identifierTip)).toHaveText('Its ID in a pattern catalogue.');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await page.getByTestId('pattern-version').fill('1.0');
  await page.getByTestId('pattern-confirm').click();
  await expect(dialog).toBeHidden();

  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  await expect(page).toHaveTitle('Argument over each hazard.sacm – Pattern – Assurance Forge');
  await expect(mode(page)).toHaveText('Pattern argument-over-each-hazard 1.0');
  await expect(page.getByTestId('modified')).toHaveCount(0);
  const explorer = page.getByRole('region', { name: 'Case Explorer' });
  await expect(explorer).toContainText('Argument over each hazard');

  // The pattern editor: a goal under G1, marked from its menu, and its line's balls.
  const top = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  let menu = await nodeMenu(page, top);
  await expect(menu.getByRole('menuitem', { name: 'Mark as uninstantiated' })).toBeVisible();
  await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 2, edges: 1 });
  const goal = (await hook(page)).selected!;
  const line = (await hook(page)).diagram!.diagram.edges[0]!;
  menu = await lineMenu(page, line.relationship, goal);
  await menu.getByRole('menuitem', { name: 'Multiplicity' }).click();
  for (const name of ['None', 'Many (solid ball)', 'Optional (hollow ball)']) {
    await expect(page.getByRole('menuitemradio', { name })).not.toHaveAttribute('aria-disabled', 'true');
  }
  await page.getByRole('menuitemradio', { name: 'Many (solid ball)' }).click();
  await expect.poll(() => ball(page, goal)).toEqual({ kind: 'many', label: null });
  expect(await marked(page, goal)).toBe(true);
  // Its label is typed in Element Properties.
  const point = await nodeCentre(page, goal);
  await page.mouse.click(point.x, point.y);
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect.poll(() => ball(page, goal)).toEqual({ kind: 'many', label: 'one per hazard' });
  // No pattern notation problem in a pattern (AF-GSN-011).
  await page.getByTestId('problem-counts').click();
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'AF-GSN-011' })).toHaveCount(0);
});

test('New pattern on the welcome page is worded in Japanese, and the window says パターン', async ({ page }) => {
  await page.goto('/?lang=ja');
  const welcome = page.getByTestId('welcome');
  // What a pattern is, behind its (?) (W3 of the UI text plan).
  const tip = welcome.getByTestId('welcome-new-pattern-tip');
  await tip.getByRole('button', { name: '新しいパターンについて' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('パターン表記を持つ、再利用できる論証です。');
  await page.keyboard.press('Escape');
  await page.getByTestId('welcome-new-pattern').click();
  const dialog = page.getByRole('dialog', { name: '新しいパターン' });
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId('pattern-name')).toHaveValue('新しいパターン');
  await expect(page.getByTestId('pattern-identifier')).toHaveValue('新しいパターン');
  await page.getByTestId('pattern-identifier').fill('hazard-pattern');
  await dialog.getByRole('button', { name: '作成' }).click();
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  await expect(page).toHaveTitle('新しいパターン.sacm – パターン – Assurance Forge');
  await expect(mode(page)).toHaveText('パターン hazard-pattern 0.1');
  const top = (await hook(page)).diagram!.diagram.nodes[0]!.id;
  const menu = await nodeMenu(page, top);
  await expect(menu.getByRole('menuitem', { name: '未具体化にする' })).toBeVisible();
});

test('a pattern file opens as a pattern, with its identifier and version', async ({ page }) => {
  await opened(page, PATTERN_FILE);
  await expect(page).toHaveTitle(`${PATTERN_FILE} – Pattern – Assurance Forge`);
  await expect(mode(page)).toHaveText('Pattern argument-over-each-command 1.0');
  // What a pattern file allows is behind the (?) beside it.
  await expect(mode(page)).not.toHaveAttribute('title');
  await page.getByTestId('pattern-mode-tip').getByRole('button', { name: 'About Pattern' }).click();
  await expect(await toggletipSaid(page.getByTestId('pattern-mode-tip'))).toHaveText('Pattern notation is set here.');
  await page.keyboard.press('Escape');
  // A case is no pattern.
  await opened(page, PATTERN);
  await expect(page).toHaveTitle(`${PATTERN} – Assurance Forge`);
  await expect(mode(page)).toHaveCount(0);
});

test('a case’s menus offer only removing pattern notation, never adding it', async ({ page }) => {
  await opened(page, PATTERN);
  // A node with no mark: nothing to set. One with a mark: Clear.
  let menu = await nodeMenu(page, 'G1');
  await expect(menu.getByRole('menuitem', { name: /uninstantiated/ })).toHaveCount(0);
  await closeMenus(page);
  menu = await nodeMenu(page, 'G3');
  await expect(menu.getByRole('menuitem', { name: 'Mark as uninstantiated' })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' })).toBeVisible();
  await closeMenus(page);

  // A line with no ball: no Multiplicity.
  menu = await lineMenu(page, 'I2', 'G3');
  await expect(menu.getByRole('menuitem', { name: 'Multiplicity' })).toHaveCount(0);
  await closeMenus(page);
  // A line with a ball: Multiplicity ▸ None alone.
  menu = await lineMenu(page, 'I2', 'G4');
  await menu.getByRole('menuitem', { name: 'Multiplicity' }).click();
  await expect(page.getByRole('menuitemradio')).toHaveText(['None']);
  await page.getByRole('menuitemradio', { name: 'None' }).click();
  await expect.poll(() => ball(page, 'G4')).toBeNull();
  await expect(status(page)).toHaveText('The ball on the line to G4 is removed.');

  // A solid ball's label: shown, removed, never typed.
  const point = await nodeCentre(page, 'G2');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-multiplicity-label')).toHaveCount(0);
  const shown = page.getByTestId('element-multiplicity-label-case');
  // On its line as on the element (#1579).
  const onIt = await onLine(page, 'I1', 'G2');
  await page.mouse.click(onIt.x, onIt.y);
  await expect(page.getByTestId('connection')).toBeVisible();
  await expect(shown).toContainText('one per command (99)');
  await expect(page.getByTestId('element-multiplicity-label')).toHaveCount(0);
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-type')).toBeVisible();
  await expect(shown).toContainText('one per command (99)');
  // In its language (#1190).
  await expect(shown.locator('[lang="en"]')).toHaveText('one per command (99)');
  // Why it is only removed: behind a (?), not standing (EP12).
  await expect(shown).not.toContainText('pattern file');
  await shown.getByRole('button', { name: 'About the label' }).click();
  await expect(await toggletipSaid(page.getByTestId('element-multiplicity-label-tip'))).toHaveText('Labels are set in a pattern file.');
  await page.keyboard.press('Escape');
  await shown.getByRole('button', { name: 'Remove label' }).press('Enter');
  await expect.poll(() => ball(page, 'G2')).toEqual({ kind: 'many', label: null });
  await expect(page.getByTestId('element-multiplicity-label-case')).toHaveCount(0);
  // The button is gone: the focus is on the panel's section, not at the page's start.
  await expect(page.getByRole('button', { name: 'Element', exact: true, expanded: true })).toBeFocused();
  await expect(page.getByTestId('element-multiplicity-label')).toHaveCount(0);

  // Clear the mark of a node with no ball left.
  menu = await nodeMenu(page, 'G4');
  await menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' }).click();
  await expect.poll(() => marked(page, 'G4')).toBe(false);
  // Not marked again in a case.
  menu = await nodeMenu(page, 'G4');
  await expect(menu.getByRole('menuitem', { name: /uninstantiated/ })).toHaveCount(0);
  await closeMenus(page);
  // Each removal is one undo step.
  const removed = (await revision(page))!;
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(removed + 1);
  expect(await marked(page, 'G4')).toBe(true);
});

test('a case’s removals are worded in Japanese', async ({ page }) => {
  await opened(page, PATTERN, '&lang=ja');
  const menu = await nodeMenu(page, 'G3');
  await expect(menu.getByRole('menuitem', { name: '未具体化の印を外す' })).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: '未具体化にする' })).toHaveCount(0);
  await closeMenus(page);
  const point = await nodeCentre(page, 'G2');
  await page.mouse.click(point.x, point.y);
  await page.getByTestId('element-multiplicity-label-case').getByRole('button', { name: 'ラベルについて' }).click();
  await expect(await toggletipSaid(page.getByTestId('element-multiplicity-label-tip'))).toHaveText('ラベルはパターンのファイルで付けます。');
  await page.keyboard.press('Escape');
  await page.getByTestId('element-multiplicity-label-remove').click();
  await expect.poll(() => ball(page, 'G2')).toEqual({ kind: 'many', label: null });
});

/** `both` is under `g` and `sub`, with no ball: a case. */
const SEVERAL = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="both"><name content="both"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="sub" target="g"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="both" target="g"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="both" target="sub"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;

test('in a case, a line whose node is under several parents shows no Multiplicity, not even a disabled one', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'several.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(SEVERAL) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  const menu = await lineMenu(page, 'i2', 'both');
  await expect(menu.getByRole('menuitem', { name: 'Multiplicity' })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: /^Remove Line/ })).toBeVisible();
});

test('a pattern’s recovery copy restored over the case says Pattern, and Undo and Redo follow it', async ({ page, context }) => {
  const CORE = 'sacm_example_core_argument.sacm.xmi';
  const text = readFileSync(`../testdata/sacm/${CORE}`, 'utf8');
  const open = async (on: Page, xmi: string) => {
    await on.goto('/');
    await on.getByTestId('open-file').setInputFiles({ name: CORE, mimeType: 'application/xml', buffer: Buffer.from(xmi) });
    await expect.poll(async () => (await on.evaluate(() => window.__assuranceForge))?.revision ?? null).toBe(1);
    await expect.poll(async () => (await hook(on)).viewport?.scale ?? null).not.toBeNull();
  };
  // The pattern, changed, and the page ended as a crash ends it.
  await open(page, asPattern(text));
  await expect(page).toHaveTitle(`${CORE} – Pattern – Assurance Forge`);
  const menu = await nodeMenu(page, 'cl_top');
  await menu.getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect.poll(() => copies(page)).toEqual([CORE]);
  await page.close({ runBeforeUnload: false });

  // The case, with the pattern's copy restored over it.
  const again = await context.newPage();
  await open(again, text);
  await expect(again).toHaveTitle(`${CORE} – Assurance Forge`);
  await again.getByTestId('recovery-restore').click();
  await expect(again).toHaveTitle(`● ${CORE} – Pattern – Assurance Forge`);
  await expect(mode(again)).toHaveText('Pattern');
  await canvas(again).focus();
  await again.keyboard.press('ControlOrMeta+z');
  await expect(again).toHaveTitle(`${CORE} – Assurance Forge`);
  await expect(mode(again)).toHaveCount(0);
  await again.keyboard.press('ControlOrMeta+Shift+z');
  await expect(again).toHaveTitle(`● ${CORE} – Pattern – Assurance Forge`);
});

test('a new pattern has nothing to undo: Undo leaves it a pattern', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('welcome-new-pattern').click();
  await page.getByTestId('pattern-confirm').click();
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  await expect(page).toHaveTitle('New pattern.sacm – Pattern – Assurance Forge');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' })).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');
  await expect(page).toHaveTitle('New pattern.sacm – Pattern – Assurance Forge');
  await expect(mode(page)).toHaveText('Pattern new-pattern 0.1');
});
