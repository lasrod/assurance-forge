// Module and contract references (R27, R28, W68 and W69 of the mapping
// record; M8 of the modular plan): drawn with their tabs; a module
// reference's tab, its module identifier and Element Properties open the
// module it names, a contract reference's its contract module (R30); one added under a Goal in
// support or as context, and under a Strategy as context, its module chosen
// in a dialog, its identifier the module's, and taken back by one undo.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid, subItem } from './patterns';
import { middleOf, toPage } from './canvasPoint';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular-references.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const nodes = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.length;
const revision = async (page: Page) => (await hook(page))?.revision;
const moduleField = (page: Page) => dialog(page).getByTestId('reference-module').getByRole('button');
const listbox = (page: Page) => page.getByRole('listbox');

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** A diagram point of the node `id` on the canvas: `at` picks it from the node as drawn. */
async function pointOf(page: Page, id: string, at: (node: { shape: { rect: Rect; tab?: Rect }; bounds: Rect }) => { x: number; y: number }) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  return toPage(page, at(node as never));
}
type Rect = { x: number; y: number; width: number; height: number };

/** The middle of a tab of the reference `id` on the page, checked big enough to click first. */
async function tabOf(page: Page, id: string, which: 'tab' | 'bottomTab' = 'tab') {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  return middleOf(page, (node.shape as { tab?: Rect; bottomTab?: Rect })[which]!, `${id}'s ${which}`);
}

const centre = (node: { bounds: Rect }) => ({ x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height * 0.75 });

/** Opens a node's menu by a right-click inside it. */
async function menuOf(page: Page, id: string) {
  const point = await pointOf(page, id, centre);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The node selected: its kind, its identifier as drawn, and the module it opens. */
async function selectedNode(page: Page) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((candidate) => candidate.id === state.selected)!;
  return [node.kind, node.text.find((line) => line.role === 'identifier')?.text ?? null, node.opensModule];
}

test('references are drawn with their tabs; a module reference opens its module, a contract reference its contract module', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const state = await hook(page);
  const drawn = (id: string) => state.diagram!.diagram.nodes.find((node) => node.id === id)!;
  expect(drawn('ref_braking').shape.type).toBe('moduleReference');
  expect(drawn('ref_contract').shape.type).toBe('contractReference');
  expect(drawn('ref_braking').opensModule).toBe('pkg_braking');
  expect(drawn('ref_contract').opensModule).toBe('contract_brakes');
  await page.screenshot({ path: test.info().outputPath('references-drawn.png') });

  // Selected: its module, its identifier the module's and read-only.
  let point = await pointOf(page, 'ref_contract', centre);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ref_contract');
  await expect(page.getByTestId('element-type')).toHaveText('Contract Reference');
  await expect(page.getByTestId('element-identifier')).toHaveValue('BrakingContract');
  await expect(page.getByTestId('element-identifier')).toHaveAttribute('readonly', '');
  await expect(page.getByTestId('element-reference-module')).toHaveText('BrakingContract');
  await expect(page.getByTestId('element-reference-open')).toHaveText('Open contract module');
  // Its tab opens its contract module (R30); the file's row shows the whole case again.
  point = await tabOf(page, 'ref_contract');
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => shown(page)).toBe('contract_brakes');
  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();

  // A module reference: its statement is its own and editable.
  point = await pointOf(page, 'ref_braking', centre);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ref_braking');
  await expect(page.getByTestId('element-type')).toHaveText('Module Reference');
  await expect(page.getByTestId('element-identifier')).toHaveValue('Braking');
  await expect(page.getByTestId('element-identifier')).toHaveAttribute('readonly', '');
  await expect(page.getByTestId('element-statement')).not.toHaveAttribute('readonly', '');
  await expect(page.getByTestId('element-reference-module')).toHaveText('Braking');
  // Open module, in Element Properties.
  await page.getByTestId('element-reference-open').click();
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  // The focus is on the canvas, not left on the page (#877).
  await expect(page.locator('.af-canvas-host')).toBeFocused();

  // Back to the whole case: the tab opens the module too.
  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  point = await tabOf(page, 'ref_steering');
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => shown(page)).toBe('pkg_steering');
});

test('a module reference is added under a goal in support, its module chosen, and taken back by one undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const before = await nodes(page);
  const menu = await menuOf(page, 'G2');
  await (await subItem(menu, 'Add', 'Module Reference…')).click();
  await expect(dialog(page)).toHaveAccessibleName('Add a module reference under G2');
  // What a reference is: behind a (?) by the title, which is not part of its name (DR1).
  const about = dialog(page).getByTestId('reference-tip');
  await about.getByRole('button', { name: 'About module references' }).click();
  await expect(await toggletipSaid(about)).toHaveText('It stands for another module’s whole argument.');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeVisible();
  // The first module it may name is chosen; G2's own is not listed.
  await expect(moduleField(page)).toContainText('Braking');
  await moduleField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^Braking$/, /^Steering$/]);
  await listbox(page).getByRole('option', { name: 'Steering', exact: true }).click();
  await expect(listbox(page)).toBeHidden();
  await expect(moduleField(page)).toContainText('Steering');
  // In support, chosen first; as context may be chosen too.
  const join = dialog(page).getByTestId('reference-join');
  await expect(join.getByRole('radio', { name: 'In support' })).toBeChecked();
  await expect(join.getByRole('radio', { name: 'As context' })).toBeEnabled();
  await page.screenshot({ path: test.info().outputPath('references-dialog.png') });
  await dialog(page).getByTestId('reference-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Module Reference Steering added.');
  await expect.poll(() => revision(page)).toBe(2);
  expect(await nodes(page)).toBe(before + 1);
  expect(await selectedNode(page)).toEqual(['moduleReference', 'Steering', 'pkg_steering']);
  // Nothing goes under it: its menu adds nothing.
  const under = await menuOf(page, (await hook(page)).selected!);
  await expect(under.getByRole('menuitem', { name: /^Add / })).toHaveCount(0);
  await page.keyboard.press('Escape');
  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await nodes(page)).toBe(before);
});

test('under a strategy a module reference is added as context only', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const menu = await menuOf(page, 'S1');
  await (await subItem(menu, 'Add', 'Module Reference…')).click();
  await expect(dialog(page)).toHaveAccessibleName('Add a module reference under S1');
  const join = dialog(page).getByTestId('reference-join');
  await expect(join.getByRole('radio', { name: 'As context' })).toBeChecked();
  await expect(join.getByRole('radio', { name: /In support/ })).toBeDisabled();
  await dialog(page).getByTestId('reference-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Module Reference Braking added.');
  const state = await hook(page);
  const line = state.diagram!.diagram.edges.find((edge) => edge.to === state.selected);
  expect([line?.from, line?.kind]).toEqual(['S1', 'inContextOf']);
});

test('a module that rests on the goal is joined as context alone (#1757)', async ({ page }) => {
  // B's goal rests on GA by an away goal: B in support of GA would close a
  // circle (AF-GSN-025). C is free.
  const element = (kind: string, id: string, more = '') => `<argumentElement xmi:type="sacm:${kind}" xmi:id="${id}"${more}><name content="${id}"/></argumentElement>`;
  const xmi = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>
<argumentPackage xmi:id="a"><name content="A"/>${element('Claim', 'GA')}</argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/>${element('Claim', 'GB')}${element('Claim', 'away', ' isCitation="true" citedElement="GA" assertionDeclaration="asCited"')}${element('AssertedInference', 'i', ' source="away" target="GB"')}</argumentPackage>
<argumentPackage xmi:id="c"><name content="C"/>${element('Claim', 'GC')}</argumentPackage>
</sacm:AssuranceCasePackage>`;
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?theme=light&lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'rests.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xmi) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
  const menu = await menuOf(page, 'GA');
  await (await subItem(menu, 'Add', 'Module Reference…')).click();
  await expect(moduleField(page)).toContainText('B');
  const join = dialog(page).getByTestId('reference-join');
  await expect(join.getByRole('radio', { name: 'As context' })).toBeChecked();
  await expect(join.getByRole('radio', { name: /In support/ })).toBeDisabled();
  await page.screenshot({ path: test.info().outputPath('references-context-only.png') });
  // C may be either: support, chosen first, comes back.
  await moduleField(page).click();
  await listbox(page).getByRole('option', { name: 'C', exact: true }).click();
  await expect(join.getByRole('radio', { name: 'In support' })).toBeChecked();
  await moduleField(page).click();
  await listbox(page).getByRole('option', { name: 'B', exact: true }).click();
  await dialog(page).getByTestId('reference-confirm').click();
  await expect(status(page)).toHaveText('Module Reference B added.');
  const state = await hook(page);
  expect(state.diagram!.diagram.edges.find((edge) => edge.to === state.selected)?.kind).toBe('inContextOf');
});

test('Joined is spaced from the Module select as fields are in the other dialogs (#1272)', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const menu = await menuOf(page, 'G2');
  await (await subItem(menu, 'Add', 'Module Reference…')).click();
  await expect(dialog(page)).toBeVisible();
  const select = (await moduleField(page).boundingBox())!;
  const joined = (await dialog(page).getByTestId('reference-join').getByText('Joined', { exact: true }).boundingBox())!;
  // 12 px between the fields, as the other dialogs set theirs (.af-away-add, .af-glossary-add).
  expect(joined.y - (select.y + select.height)).toBeGreaterThanOrEqual(12);
});

test('the dialog and the menu are in Japanese', async ({ page }) => {
  await opened(page, '&theme=light&lang=ja');
  const menu = await menuOf(page, 'G2');
  await (await subItem(menu, '追加', 'モジュール参照…')).click();
  await expect(dialog(page)).toHaveAccessibleName('G2 の下にモジュール参照を追加');
  await expect(dialog(page).getByTestId('reference-join').getByRole('radio', { name: '支持として' })).toBeChecked();
});

// #883 review: Open module asks the canvas to take the focus once its module
// is shown. Another module opened from the Case Explorer before then takes
// that back: neither that one's arrival nor the first module's, opened later
// from the Explorer, takes the focus from the tree.
test('Open module then another module from the Case Explorer: the focus stays in the tree', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const point = await pointOf(page, 'ref_braking', centre);
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-reference-open')).toBeVisible();
  const canvas = page.locator('.af-canvas-host');
  const row = (name: string) => explorer(page).getByRole('treeitem', { name: `${name} Argument`, exact: true });
  await expect(row('Steering')).toBeVisible();
  // Open module (Braking), and at once Steering from the Explorer: both asked
  // before either diagram comes.
  await page.evaluate(() => {
    const steering = [...document.querySelectorAll<HTMLElement>('.af-explorer [role="tree"] [role="treeitem"]')].find((item) => item.getAttribute('aria-label')?.startsWith('Steering') || item.textContent?.startsWith('SteeringArgument'))!;
    document.querySelector<HTMLElement>('[data-testid="element-reference-open"]')!.click();
    steering.focus();
    steering.click();
  });
  await expect.poll(() => shown(page)).toBe('pkg_steering');
  await page.waitForTimeout(300);
  await expect(canvas).not.toBeFocused();
  // Braking from the Explorer: its arrival does not answer the link's request.
  await row('Braking').focus();
  await row('Braking').click();
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  await page.waitForTimeout(300);
  await expect(canvas).not.toBeFocused();
});
