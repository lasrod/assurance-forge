// An away goal, solution, context, assumption or justification added from a
// node's menu (W60 to W63 and W66 of the mapping record; M3 and M4 of the
// modular plan): a module chosen,
// or every module, then an element of it from a table that a filter
// narrows; one undo step; read as a citation, its texts shown as values,
// with Edit in its module (R3);
// and a removal refused naming the away elements that cite it.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid, subItem } from './patterns';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const nodes = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.length;
const revision = async (page: Page) => (await hook(page))?.revision;

/** The dialog's parts: the module select, the filter, the table and its count. */
const moduleField = (page: Page) => dialog(page).getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ });
const filter = (page: Page) => dialog(page).getByTestId('away-filter');
const table = (page: Page) => dialog(page).getByTestId('away-elements').getByRole('grid');
const rows = (page: Page) => table(page).locator('tbody [role="row"]');
const headings = (page: Page) => table(page).getByRole('columnheader');
const count = (page: Page) => dialog(page).getByTestId('away-count');
const listbox = (page: Page) => page.getByRole('listbox');

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Opens a node's menu by a right-click on its centre, as drawn. */
async function menuOf(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The away element added: its kind, the identifier it repeats and its module, as drawn. */
async function addedAway(page: Page) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((candidate) => candidate.id === state.selected)!;
  return [node.kind, node.text.find((line) => line.role === 'identifier')?.text ?? null, node.away?.label.map((line) => line.text).join(' ') ?? null];
}

/** Chooses a module, or All modules, with the pointer. */
async function chooseModule(page: Page, name: string) {
  await moduleField(page).click();
  await listbox(page).getByRole('option', { name, exact: true }).click();
  await expect(listbox(page)).toBeHidden();
  await expect(moduleField(page)).toContainText(name);
}

/** Each row as its identifier, its module when the table has that column, its name and statement. */
async function rowTexts(page: Page) {
  const texts: string[][] = [];
  for (const row of await rows(page).all()) texts.push(await row.locator('.datum-table-cell-text').allTextContents());
  return texts;
}

/** Adds the module Steering, with a Goal in it, and goes back to the vehicle module. Answers the Goal's identifier. */
async function steeringWithAGoal(page: Page) {
  await explorer(page).getByRole('treeitem', { name: 'Vehicle Argument' }).click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Vehicle' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await page.keyboard.type('Steering');
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module Steering added.');
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, { button: 'right' });
  await page.getByRole('menu', { name: 'Add' }).getByRole('menuitem', { name: /^Add Goal/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(1);
  const goal = (await hook(page)).diagram!.diagram.nodes[0]!.text.find((line) => line.role === 'identifier')!.text;
  await explorer(page).getByRole('treeitem', { name: 'Vehicle Argument' }).click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  return goal;
}

test('an away goal is added from a module and a row of its table, read-only, opened in its module, and taken back by one undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const before = await nodes(page);
  const menu = await menuOf(page, 'G1');
  // The away kinds are under Add ▸, after the kinds, each opening the dialog.
  const goal = await subItem(menu, 'Add', 'Away Goal…');
  await expect(page.getByRole('menu', { name: 'Add', exact: true }).getByRole('menuitem', { name: /^Away/ })).toHaveText([
    'Away Goal…',
    'Away Solution…',
    'Away Context…',
    'Away Assumption…',
    'Away Justification…',
  ]);
  await goal.click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away goal under G1');
  // The first module with goals to cite is chosen; the filter has the focus.
  await expect(moduleField(page)).toHaveAccessibleName(/Braking.*Module/);
  await expect(filter(page)).toBeFocused();
  // What an away element is: behind a (?) by the title, which is not part of its name (DA1).
  const about = dialog(page).getByTestId('away-tip');
  await expect(dialog(page).locator('p').filter({ hasText: 'repeats an element' })).toHaveCount(0);
  await about.getByRole('button', { name: 'About away elements' }).click();
  await expect(await toggletipSaid(about)).toHaveText('It repeats an element of another module.');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeVisible();
  // The select: every module, then the modules with their counts. The other
  // module, with the goals an away goal may cite: not the interface's citation.
  await moduleField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^All modules\s*2 goals$/, /^Braking\s*2 goals$/]);
  await page.keyboard.press('Escape');
  await expect(listbox(page)).toBeHidden();
  await expect(dialog(page)).toBeVisible();
  // A table of the module's goals, the first chosen, without a Module column.
  await expect(headings(page)).toHaveText(['Identifier', 'Name', 'Statement']);
  expect(await rowTexts(page)).toEqual([
    ['BG1', 'BrakingSafe', 'The braking system is acceptably safe.'],
    ['BG2', 'EmergencyStop', 'Emergency braking stops the vehicle within the required distance.'],
  ]);
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'true');
  await expect(count(page)).toHaveText('2 goals');
  // Support or context, one choice, as a module reference's (R5): support first.
  const join = dialog(page).getByRole('radiogroup', { name: 'Joined' });
  await expect(join.getByRole('radio', { name: 'In support' })).toBeChecked();
  await expect(join.getByRole('radio', { name: 'As context' })).toBeEnabled();
  // A row chosen with the pointer.
  await rows(page).nth(1).click();
  await expect(rows(page).nth(1)).toHaveAttribute('aria-selected', 'true');
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'false');
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Goal BG2 of module Braking added.');
  await expect.poll(() => revision(page)).toBe(2);
  expect(await nodes(page)).toBe(before + 1);
  expect(await addedAway(page)).toEqual(['goal', 'BG2', 'Braking']);

  // Its texts are the cited goal's: shown as values, never as fields that
  // refuse typing, and no sentence says why (W62; R3, EP8).
  await expect(page.getByTestId('element-identifier')).toHaveText('BG2');
  await expect(page.getByTestId('element-statement')).not.toBeEmpty();
  await expect(page.getByTestId('element-properties').getByRole('textbox')).toHaveCount(0);
  await expect(page.getByTestId('element-support')).toHaveCount(0);
  await expect(page.getByTestId('element-public')).toHaveCount(0);
  await expect(page.getByTestId('element-properties')).not.toContainText('changed there');
  await expect(page.getByTestId('element-away-open')).toHaveText('Edit in Braking');
  // A value read only is a group named by its label: the link is heard with it (#1298).
  await expect(page.getByTestId('element-properties').getByRole('group', { name: 'Module', exact: true })).toContainText('Edit in Braking');
  expect(await revision(page)).toBe(2);

  // Nothing is added under it (W61): its menu adds only what challenges it.
  const awayMenu = await menuOf(page, (await hook(page)).selected!);
  await expect(awayMenu.getByRole('menuitem', { name: 'Add', exact: true })).toHaveCount(0);
  await subItem(awayMenu, 'Challenge', 'Counter Goal');
  await expect(page.getByRole('menu', { name: 'Challenge', exact: true }).getByRole('menuitem')).toHaveText([/^Counter Goal$/, /^Counter Evidence$/, /^Mark Defeated/]);
  await page.keyboard.press('Escape');

  // Edit in Braking: the package that holds the cited goal, with it selected.
  await page.getByTestId('element-away-open').click();
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).selected).toBe('BG2');

  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();
  expect(await nodes(page)).toBe(before);
});

test('All modules adds a Module column and filters every module; a module with nothing of the kind says why', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const steering = await steeringWithAGoal(page);
  const before = await nodes(page);
  const start = (await revision(page))!;

  // An away assumption: Steering has none, so it is listed and cannot be chosen.
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Assumption…')).click();
  await moduleField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^All modules\s*1 assumption$/, /^Braking\s*1 assumption$/, /^Steering\s*No assumptions$/]);
  const none = listbox(page).getByRole('option', { name: 'Steering' });
  await expect(none).toHaveAttribute('aria-disabled', 'true');
  await expect(none).toHaveAccessibleDescription('No assumptions');
  // A click on it chooses nothing, as Enter on it does not.
  await none.click({ force: true });
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await expect(none).toBeFocused();
  await page.keyboard.press('Enter');
  await page.keyboard.press('Escape');
  await expect(listbox(page)).toBeHidden();
  await expect(moduleField(page)).toHaveAccessibleName(/Braking/);
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();

  // An away goal from every module: the table gains a Module column.
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  await expect(count(page)).toHaveText('2 goals');
  await chooseModule(page, 'All modules');
  await expect(headings(page)).toHaveText(['Identifier', 'Module', 'Name', 'Statement']);
  expect((await rowTexts(page)).map((row) => row.slice(0, 2))).toEqual([
    ['BG1', 'Braking'],
    ['BG2', 'Braking'],
    [steering, 'Steering'],
  ]);
  await expect(count(page)).toHaveText('3 goals');
  // The chosen row stays chosen when every module is shown.
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'true');

  // The filter searches every module: the braking goals by a word of their
  // statements, case ignored, then by an identifier, which the Steering
  // goal's is part of, from both modules.
  await filter(page).fill('BRAKING');
  await expect.poll(async () => (await rowTexts(page)).map((row) => row[0])).toEqual(['BG1', 'BG2']);
  await expect(count(page)).toHaveText('2 of 3 goals');
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'true');
  // The braking goals whose identifier, name or statement holds it too.
  const braking = [
    ['BG1', 'BrakingSafe', 'The braking system is acceptably safe.'],
    ['BG2', 'EmergencyStop', 'Emergency braking stops the vehicle within the required distance.'],
  ];
  const matching = [...braking.filter((texts) => texts.some((text) => text.toLowerCase().includes(steering.toLowerCase()))).map(([id]) => [id, 'Braking']), [steering, 'Steering']];
  await filter(page).fill(steering);
  await expect.poll(async () => (await rowTexts(page)).map((row) => row.slice(0, 2))).toEqual(matching);
  await expect(count(page)).toHaveText(`${matching.length} of 3 goals`);
  // The chosen row is filtered out: the first left is chosen.
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'true');
  await rows(page).last().click();
  await filter(page).fill('nothing like it');
  await expect(rows(page)).toHaveText(['Nothing matches “nothing like it”.']);
  await expect(dialog(page).getByTestId('away-confirm')).toHaveAttribute('aria-disabled', 'true');
  await expect(dialog(page).getByTestId('away-confirm')).toHaveAccessibleDescription('Nothing matches “nothing like it”.');
  // Back: the Steering goal is still chosen, and Enter in the filter adds it.
  await filter(page).fill(steering);
  await expect(rows(page).last()).toHaveAttribute('aria-selected', 'true');
  await filter(page).press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText(`Away Goal ${steering} of module Steering added.`);
  expect(await addedAway(page)).toEqual(['goal', steering, 'Steering']);
  expect(await nodes(page)).toBe(before + 1);

  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(start + 2);
  expect(await nodes(page)).toBe(before);
});

test('a new, empty module is listed and says it has no goals', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  await explorer(page).getByRole('treeitem', { name: 'Vehicle Argument' }).click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Vehicle' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await page.keyboard.type('Empty');
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Module Empty added.');
  await explorer(page).getByRole('treeitem', { name: 'Vehicle Argument' }).click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();

  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  await expect(moduleField(page)).toHaveAccessibleName(/Braking.*Module/);
  await moduleField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^All modules\s*2 goals$/, /^Braking\s*2 goals$/, /^Empty\s*No goals$/]);
  const empty = listbox(page).getByRole('option', { name: 'Empty' });
  await expect(empty).toHaveAttribute('aria-disabled', 'true');
  await expect(empty).toHaveAccessibleDescription('No goals');
  await page.keyboard.press('Escape');
  await expect(listbox(page)).toBeHidden();
  await expect(moduleField(page)).toHaveAccessibleName(/Braking/);
});

test('with the keyboard alone, every module is chosen, then a row, and Enter adds it', async ({ page }) => {
  await opened(page, '&theme=dark&lang=en');
  const before = await nodes(page);
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  await expect(filter(page)).toBeFocused();
  // Back to the module select; Enter opens it on Braking, Up goes to All modules.
  await page.keyboard.press('Shift+Tab');
  await expect(moduleField(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(listbox(page).getByRole('option', { name: 'Braking' })).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(listbox(page).getByRole('option', { name: 'All modules' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(listbox(page)).toBeHidden();
  await expect(moduleField(page)).toBeFocused();
  await expect(headings(page)).toHaveText(['Identifier', 'Module', 'Name', 'Statement']);
  // Past the filter to the table, on the chosen row; Down chooses the next.
  await page.keyboard.press('Tab');
  await expect(filter(page)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(rows(page).nth(0)).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).nth(1)).toBeFocused();
  await expect(rows(page).nth(1)).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Goal BG2 of module Braking added.');
  expect(await nodes(page)).toBe(before + 1);
});

test('an away goal may be joined as context, and an away assumption is joined as one, each taken back by undo', async ({ page }) => {
  await opened(page, '&theme=dark&lang=en');
  const before = await nodes(page);
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  await dialog(page).getByRole('radiogroup', { name: 'Joined' }).getByRole('radio', { name: 'As context' }).check();
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('Away Goal BG1 of module Braking added.');
  const context = await hook(page);
  const added = context.selected!;
  expect(context.diagram!.diagram.edges.some((edge) => edge.kind === 'inContextOf' && edge.from === 'G1' && edge.to === added)).toBe(true);

  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Assumption…')).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away assumption under G1');
  await expect(dialog(page).getByTestId('away-join')).toHaveCount(0);
  expect(await rowTexts(page)).toEqual([['BA1', 'DriverAttentive', 'The driver can brake when warned.']]);
  await expect(count(page)).toHaveText('1 assumption');
  // A double click on the row adds it.
  await rows(page).nth(0).dblclick();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Assumption BA1 of module Braking added.');
  expect(await addedAway(page)).toEqual(['assumption', 'BA1', 'Braking']);
  expect(await nodes(page)).toBe(before + 2);

  // Undo takes each back, the last first.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => nodes(page)).toBe(before + 1);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => nodes(page)).toBe(before);
});

test('a removal is refused while away elements cite what it would delete, naming them apart', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  await (await menuOf(page, 'BJ1')).getByRole('menuitem', { name: 'Remove' }).click();
  // Two of one module citing one element read the same, so each says its SACM ID.
  await expect(status(page)).toHaveText(
    'Nothing changed. Away elements cite it or what goes with it: BJ1 (Vehicle, SACM ID away_justification_cited), BJ1 (Vehicle, SACM ID away_justification_axiomatic). Remove them first.',
  );
  expect(await revision(page)).toBe(1);
});

test('an away justification is added in Japanese, and taken back by undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=ja');
  const before = await nodes(page);
  const menu = await menuOf(page, 'G1');
  const justification = await subItem(menu, '追加', '外部正当化…');
  await expect(page.getByRole('menu', { name: '追加', exact: true }).getByRole('menuitem', { name: /^外部/ })).toHaveText(['外部ゴール…', '外部ソリューション…', '外部コンテキスト…', '外部仮定…', '外部正当化…']);
  await justification.click();
  await expect(dialog(page)).toHaveAccessibleName('G1 の下に外部正当化を追加');
  await expect(moduleField(page)).toHaveAccessibleName(/Braking.*モジュール/);
  await expect(filter(page)).toHaveAttribute('placeholder', '識別子、名前、記述');
  await expect(dialog(page).getByText('絞り込み', { exact: true })).toBeVisible();
  await expect(headings(page)).toHaveText(['識別子', '名前', '記述']);
  await expect(table(page)).toHaveAccessibleName('Braking から引用する正当化');
  await expect(count(page)).toHaveText('正当化 1 件');
  await moduleField(page).click();
  await expect(listbox(page).getByRole('option')).toHaveText([/^すべてのモジュール\s*正当化 1 件$/, /^Braking\s*正当化 1 件$/]);
  await listbox(page).getByRole('option', { name: 'すべてのモジュール' }).click();
  await expect(headings(page)).toHaveText(['識別子', 'モジュール', '名前', '記述']);
  await filter(page).fill('該当なし');
  await expect(rows(page)).toHaveText(['「該当なし」に一致するものはありません。']);
  await expect(count(page)).toHaveText('正当化 1 件中 0 件');
  await filter(page).fill('');
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('モジュール Braking の外部正当化 BJ1 を追加しました。');
  await expect(page.getByTestId('element-away-open')).toHaveText('Braking で編集');
  expect(await nodes(page)).toBe(before + 1);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => nodes(page)).toBe(before);
});

test('an away solution and an away context are added, read-only, opened in their module, and each taken back by undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const before = await nodes(page);
  // Under a Strategy no solution goes (W4), a context does (W5).
  const strategy = await menuOf(page, 'S1');
  await subItem(strategy, 'Add', 'Away Goal…');
  await expect(page.getByRole('menu', { name: 'Add', exact: true }).getByRole('menuitem', { name: /^Away/ })).toHaveText(['Away Goal…', 'Away Context…', 'Away Assumption…', 'Away Justification…']);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');

  // An away solution under G1: evidence, with no choice of join.
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Solution…')).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away solution under G1');
  await expect(dialog(page).getByTestId('away-join')).toHaveCount(0);
  await expect(table(page)).toHaveAccessibleName('The solution to cite, from Braking');
  expect(await rowTexts(page)).toEqual([['BSn1', 'BrakeTestReport', 'Brake test report.']]);
  await expect(count(page)).toHaveText('1 solution');
  await dialog(page).getByTestId('away-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Solution BSn1 of module Braking added.');
  expect(await addedAway(page)).toEqual(['solution', 'BSn1', 'Braking']);
  const solution = (await hook(page)).selected!;
  const lines = (await hook(page)).diagram!.diagram.edges;
  expect(lines.some((edge) => edge.kind === 'supportedBy' && edge.from === 'G1' && edge.to === solution)).toBe(true);
  expect(await nodes(page)).toBe(before + 1);

  // Its texts are the cited solution's, read-only; its evidence is there.
  await expect(page.getByTestId('element-type')).toHaveText('Away Solution');
  await expect(page.getByTestId('element-identifier')).toHaveText('BSn1');
  await expect(page.getByTestId('element-properties').getByRole('textbox')).toHaveCount(0);
  await expect(page.getByTestId('element-away-open')).toHaveText('Edit in Braking');
  await expect(page.getByTestId('element-location')).toHaveCount(0);
  // Its evidence is the cited solution's: no Evidence section here (EP9).
  await expect(page.getByTestId('element-properties')).not.toContainText('Evidence');
  // Nothing is added under it (W61): only what challenges it, and the ACP
  // any Solution offers to say why it has none (SACM 2.3 cannot hold it).
  const awayMenu = await menuOf(page, solution);
  await expect(awayMenu.getByRole('menuitem', { name: /^Add / })).toHaveText(['Add ACP']);
  await subItem(awayMenu, 'Challenge', 'Counter Goal');
  await expect(page.getByRole('menu', { name: 'Challenge', exact: true }).getByRole('menuitem')).toHaveText([/^Counter Goal$/, /^Counter Evidence$/, /^Mark Defeated/]);
  await page.keyboard.press('Escape');

  // An away context under S1, joined as context.
  await (await subItem((await menuOf(page, 'S1')), 'Add', 'Away Context…')).click();
  await expect(dialog(page)).toHaveAccessibleName('Add an away context under S1');
  await expect(dialog(page).getByTestId('away-join')).toHaveCount(0);
  expect(await rowTexts(page)).toEqual([['BC1', 'OperatingConditions', 'Public roads, dry and wet.']]);
  await expect(count(page)).toHaveText('1 context');
  await rows(page).nth(0).dblclick();
  await expect(dialog(page)).toBeHidden();
  await expect(status(page)).toHaveText('Away Context BC1 of module Braking added.');
  expect(await addedAway(page)).toEqual(['context', 'BC1', 'Braking']);
  const context = (await hook(page)).selected!;
  expect((await hook(page)).diagram!.diagram.edges.some((edge) => edge.kind === 'inContextOf' && edge.from === 'S1' && edge.to === context)).toBe(true);
  // The cited element's statement in each language, read only, labelled with it (LG2).
  await expect(page.getByTestId('element-statement')).toContainText('Public roads, dry and wet.');
  expect(await nodes(page)).toBe(before + 2);

  // Edit in Braking: the package that holds the cited context, with it selected.
  await page.getByTestId('element-away-open').click();
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).selected).toBe('BC1');

  // Undo takes each back, the last first.
  await page.keyboard.press('ControlOrMeta+z');
  await page.keyboard.press('ControlOrMeta+z');
  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();
  await expect.poll(() => nodes(page)).toBe(before);
});

test('removing a solution that away solutions cite is refused, naming them apart', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  await (await menuOf(page, 'BSn1')).getByRole('menuitem', { name: 'Remove' }).click();
  // Two of one module citing one element read the same, so each says its SACM ID.
  await expect(status(page)).toHaveText(
    'Nothing changed. Away elements cite it or what goes with it: BSn1 (Vehicle, SACM ID away_solution), BSn1 (Vehicle, SACM ID away_solution_interface). Remove them first.',
  );
  expect(await revision(page)).toBe(1);
});

test('an away context is added in Japanese, and taken back by undo', async ({ page }) => {
  await opened(page, '&theme=light&lang=ja');
  const before = await nodes(page);
  await (await subItem((await menuOf(page, 'G1')), '追加', '外部コンテキスト…')).click();
  await expect(dialog(page)).toHaveAccessibleName('G1 の下に外部コンテキストを追加');
  await expect(table(page)).toHaveAccessibleName('Braking から引用するコンテキスト');
  await expect(count(page)).toHaveText('コンテキスト 1 件');
  await dialog(page).getByTestId('away-confirm').click();
  await expect(status(page)).toHaveText('モジュール Braking の外部コンテキスト BC1 を追加しました。');
  await expect(page.getByTestId('element-statement-second')).toContainText('乾いた路面と濡れた路面の公道。');
  await expect(page.getByTestId('element-away-open')).toHaveText('Braking で編集');
  expect(await nodes(page)).toBe(before + 1);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => nodes(page)).toBe(before);
});
