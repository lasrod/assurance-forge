// A pattern's parameters (pattern templates plan, T3: TP5, TP6, TP8; R34
// and W79 of the mapping record). Pattern Properties lists each token the
// pattern's texts use with the definition of the abstract term that
// declares it; a token no term declares offers Declare, a parameter no text
// uses offers Remove, and the Problems panel says both with the same
// repairs. The Glossary marks a parameter as one. Screenshots of each, in
// English and Japanese, go to each test's folder under ui/test-results/.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';

const PATTERN_FILE = 'pattern-file.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const rows = (page: Page) => page.getByRole('listbox', { name: /Problems|問題/ }).getByRole('option');
const offered = (page: Page) => page.getByTestId('problem-repair');
const revision = async (page: Page) => (await hook(page))?.revision;
const count = (page: Page) => page.getByTestId('pattern-parameters-count');
const row = (page: Page, at: number) => page.getByTestId(`pattern-parameter-row-${at}`);
const definition = (page: Page, at: number) => page.getByTestId(`pattern-parameter-${at}`);
const action = (page: Page, at: number) => page.getByTestId(`pattern-parameter-action-${at}`);

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${PATTERN_FILE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function select(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  await page.mouse.click(box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX, box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** G1's statement set to `text` in Element Properties, as the user does. */
async function statement(page: Page, text: string, tab = 'Element') {
  await select(page, 'G1');
  await page.getByRole('tab', { name: tab, exact: true }).click();
  // The Japanese interface shows the Japanese texts first (#1454).
  if (tab !== 'Element') await showLanguage(page, 'EN');
  const before = (await revision(page))!;
  const field = page.getByTestId('element-statement');
  await field.fill(text);
  await field.press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(before + 1);
}

async function screenshot(page: Page, name: string, browserName: string) {
  if (browserName !== 'chromium') return;
  await page.screenshot({ path: test.info().outputPath(`${name}.png`) });
}

test('Pattern Properties lists the parameters, declares a token, sets its definition and removes it when unused', async ({ page, browserName }) => {
  await opened(page);
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  // The fixture's one parameter, its definition, and the nodes that use it.
  await expect(count(page)).toHaveText('1 parameter');
  // A field for each language the definition is written in (LG2), each named by the token.
  await expect(definition(page, 0)).toHaveAccessibleName('{command} EN, English');
  await expect(definition(page, 0)).toHaveValue('A command the desktop shell offers its interface.');
  await expect(row(page, 0)).toContainText('Used by G2, C2, G3, G4, Sn1');
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveCount(0);

  // A token written in G1, which is concrete: listed first, not declared.
  await statement(page, 'Every {item} of the desktop shell is checked.');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(count(page)).toHaveText('2 parameters');
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveText('Not declared');
  await expect(row(page, 0)).toContainText('Used by G1');
  await screenshot(page, 'en-pattern-properties-parameters', browserName);

  // Declare: one undo step, and the focus goes to its definition.
  await action(page, 0).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Parameter {item} declared.');
  await expect(definition(page, 0)).toBeFocused();
  await expect(definition(page, 0)).toHaveValue('');
  await definition(page, 0).fill('An item of the desktop shell.');
  await definition(page, 0).press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveCount(0);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(definition(page, 0)).toHaveValue('');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveText('Not declared');
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect(definition(page, 0)).toHaveValue('An item of the desktop shell.');

  // Its use gone, it is not used, and Remove takes it out.
  await statement(page, 'Every command of the desktop shell is checked.');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(count(page)).toHaveText('2 parameters');
  await expect(page.getByTestId('pattern-parameter-state-1')).toHaveText('Not used');
  await expect(definition(page, 1)).toHaveValue('An item of the desktop shell.');
  // Problems says it too, with the same repair; choosing it leaves the diagram's selection be.
  await page.getByTestId('problem-counts').click();
  const unused = rows(page).filter({ hasText: 'AF-GSN-028' });
  await expect(unused).toContainText('No name, statement or label uses the parameter {item}.');
  await unused.click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the parameter {item}');
  expect((await hook(page)).selected).toBe('G1');
  await action(page, 1).focus();
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Parameter {item} removed.');
  await expect(count(page)).toHaveText('1 parameter');
  // The focus goes on to the row before, not to the page.
  await expect(definition(page, 0)).toBeFocused();
});

test('the token checks are listed with their repairs, and a repair declares the token', async ({ page, browserName }) => {
  await opened(page);
  await statement(page, 'Every {item} of the desktop shell is checked.');
  await page.getByTestId('problem-counts').click();
  const undeclared = rows(page).filter({ hasText: 'AF-GSN-027' });
  await expect(undeclared).toHaveCount(1);
  await expect(undeclared).toContainText('Goal G1 uses {item}, which no parameter declares.');
  await expect(undeclared).toContainText('GSN3-PAT-007');
  const concrete = rows(page).filter({ hasText: 'AF-GSN-029' });
  await expect(concrete).toContainText('Goal G1 uses {item}, but is not marked uninstantiated.');
  await concrete.click();
  await expect(offered(page).getByRole('button')).toHaveText('Mark G1 as uninstantiated');
  await undeclared.click();
  await expect(offered(page).getByRole('button')).toHaveText('Declare {item} as a parameter');
  await screenshot(page, 'en-token-check-repair', browserName);
  await offered(page).getByRole('button').focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Parameter {item} declared.');
  // The repair's button is gone with its problem: the focus goes to the list, not the page (#860).
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option').and(page.locator('[tabindex="0"]'))).toBeFocused();
  await expect(rows(page).filter({ hasText: 'AF-GSN-027' })).toHaveCount(0);
  // Nothing else changed: G1 is still concrete.
  await expect(rows(page).filter({ hasText: 'AF-GSN-029' })).toHaveCount(1);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(rows(page).filter({ hasText: 'AF-GSN-027' })).toHaveCount(1);
});

test('a token in an ACP’s description is listed as used, by the ACP’s label', async ({ page }) => {
  // #847's blind spot: the description is drawn, though it is no node.
  await opened(page);
  const edge = (await hook(page)).diagram!.diagram.edges.find((candidate) => candidate.relationship === 'X1')!;
  const [a, b] = edge.points;
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  const at = { x: a.x + (b.x - a.x) / 3, y: a.y + (b.y - a.y) / 3 };
  await page.mouse.click(box.x + at.x * view.scale + view.offsetX, box.y + at.y * view.scale + view.offsetY, { button: 'right' });
  await page.getByRole('menu', { name: 'Line' }).getByRole('menuitem', { name: 'Add ACP with Description' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  const description = page.getByTestId('element-statement');
  await expect(description).toBeFocused();
  await page.keyboard.type('{command} is listed in C1.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(() => revision(page)).toBe(3);
  const label = (await hook(page)).diagram!.diagram.edges.flatMap((candidate) => candidate.acps)[0].label.text;
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(count(page)).toHaveText('1 parameter');
  await expect(row(page, 0)).toContainText(`Used by G2, C2, G3, G4, Sn1, ${label}`);
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveCount(0);
});

test('the Glossary marks a parameter as one', async ({ page, browserName }) => {
  await opened(page);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  const list = page.getByTestId('glossary-list');
  const parameter = list.getByRole('treeitem', { name: /^\{command\}/ });
  await expect(parameter).toHaveText(/^\{command\}\s*Parameter/);
  await parameter.click();
  await expect(page.getByTestId('glossary-kind')).toHaveText('Parameter');
  // Its label names it (#1298).
  await expect(page.getByRole('group', { name: 'Kind', exact: true })).toContainText('Parameter');
  await expect(page.getByTestId('glossary-definition')).toHaveValue('A command the desktop shell offers its interface.');
  await screenshot(page, 'en-glossary-parameter', browserName);
});

test('in Japanese, the parameters, the token check and the Glossary are worded so', async ({ page, browserName }) => {
  await opened(page, '&lang=ja');
  await page.getByRole('tab', { name: 'パターン', exact: true }).click();
  await expect(count(page)).toHaveText('1 個のパラメータ');
  await expect(page.getByTestId('pattern-parameter-0-second')).toHaveValue('デスクトップシェルがインターフェースに提供するコマンド。');
  await statement(page, '{item} を検査する。', '要素');
  await page.getByRole('tab', { name: 'パターン', exact: true }).click();
  await expect(page.getByTestId('pattern-parameter-state-0')).toHaveText('未宣言');
  await expect(action(page, 0)).toHaveText('宣言');
  await screenshot(page, 'ja-pattern-properties-parameters', browserName);
  await page.getByTestId('problem-counts').click();
  const undeclared = rows(page).filter({ hasText: 'AF-GSN-027' });
  await expect(undeclared).toContainText('ゴール G1 が使う {item} を宣言するパラメータがありません。');
  await undeclared.click();
  await expect(offered(page).getByRole('button')).toHaveText('{item} をパラメータとして宣言する');
  await screenshot(page, 'ja-token-check-repair', browserName);
  await page.getByRole('tab', { name: '用語集', exact: true }).click();
  const parameter = page.getByTestId('glossary-list').getByRole('treeitem', { name: /^\{command\}/ });
  await expect(parameter).toHaveText(/^\{command\}\s*パラメータ/);
  await parameter.click();
  await expect(page.getByTestId('glossary-kind')).toHaveText('パラメータ');
  await screenshot(page, 'ja-glossary-parameter', browserName);
});
