// The Support choice in Element Properties (UT7 and R1 of
// docs/roadmap/ui-text.md): one segmented control of None, Undeveloped and
// By contract in place of the Undeveloped checkbox and the read-only "To be
// supported by contract" row. Each switch is one edit (W26, W70) and one
// undo step; one mark chosen in place of the other is said at the choice and
// in the status line, with Undo (UT3); a mark out of date keeps the choice to
// clear it (EP3); By contract is unavailable on a counter goal and in a
// contract module, saying why (UT4). The goal's menu keeps its items.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { consequence, toggletipSaid } from './patterns';
import { exactly } from './waits';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular-contract.sacm.xmi';
const CHECKS = 'modular-contract-checks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const support = (page: Page) => page.getByTestId('element-support');
const option = (page: Page, name: string) => support(page).getByRole('radio', { name });
const popup = consequence;
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, sample = SAMPLE, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

async function centre(page: Page, id: string) {
  const area = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return { x: area.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, y: area.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY };
}

async function select(page: Page, id: string) {
  const at = await centre(page, id);
  await page.mouse.click(at.x, at.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
  await expect(page.getByTestId('element-properties')).not.toHaveAttribute('aria-busy');
}

async function menuOf(page: Page, id: string) {
  const at = await centre(page, id);
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The node's marks under it, as drawn: `contract`, `undeveloped`, both or neither. */
async function marks(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return (node?.decorators ?? [])
    .map((decorator) => decorator.type)
    .filter((type) => type === 'contract' || type === 'undeveloped')
    .sort();
}

test('each switch is one edit, drawn and said, and one undo step; the goal’s menu keeps its items', async ({ page }) => {
  await opened(page);
  await select(page, 'G3');
  await expect(option(page, 'Undeveloped')).toBeChecked();
  // Undeveloped to By contract: the one mark in place of the other, said at the choice too.
  await option(page, 'By contract').check();
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await expect(status(page)).toHaveText('G3 marked as to be supported by contract, in place of its undeveloped mark.');
  await expect(popup(page)).toContainText('G3 marked as to be supported by contract, in place of its undeveloped mark.');
  await expect(page.getByTestId('status-undo')).toBeVisible();
  await expect(page.getByTestId('element-type')).toHaveText('Goal, to be supported by contract');
  // By contract to None: one mark cleared, nothing else, so no popup.
  await option(page, 'None').check();
  await expect.poll(() => marks(page, 'G3')).toEqual([]);
  await expect(status(page)).toHaveText('To-be-supported-by-contract mark of G3 cleared.');
  await expect(popup(page)).toBeHidden();
  await expect(page.getByTestId('status-undo')).toBeVisible();
  // None to By contract, and back to Undeveloped.
  await option(page, 'By contract').check();
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await expect(status(page)).toHaveText('G3 marked as to be supported by contract.');
  await option(page, 'Undeveloped').check();
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
  await expect(popup(page)).toContainText('G3 marked as undeveloped, in place of its to-be-supported-by-contract mark.');
  await expect.poll(() => revision(page)).toBe(5);
  // One undo step each, the choice following.
  await page.locator('.af-canvas-host').focus();
  for (const [expected, checked] of [
    [['contract'], 'By contract'],
    [[], 'None'],
    [['contract'], 'By contract'],
    [['undeveloped'], 'Undeveloped'],
  ] as const) {
    await page.keyboard.press('ControlOrMeta+z');
    await expect.poll(() => marks(page, 'G3')).toEqual(expected);
    await expect(option(page, checked)).toBeChecked();
  }
  await expect.poll(() => revision(page)).toBe(9);
  // The goal's menu keeps both items.
  const menu = await menuOf(page, 'G3');
  await expect(menu.getByRole('menuitem', { name: 'Clear the undeveloped mark' })).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Mark as to be supported by contract' })).toBeVisible();
  await page.keyboard.press('Escape');
});

test('the popup’s Undo takes back a contract mark that replaced the undeveloped one', async ({ page }) => {
  await opened(page);
  await select(page, 'G3');
  await option(page, 'By contract').check();
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await popup(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
  await expect(popup(page)).toBeHidden();
  await expect(option(page, 'Undeveloped')).toBeChecked();
  await expect(status(page)).toHaveText('Undone: G3 marked as to be supported by contract, in place of its undeveloped mark.');
  await expect.poll(() => revision(page)).toBe(3);
});

test('the arrow keys pass options without marking them: the choice is made where they rest, on Enter, or on leaving it', async ({ page }) => {
  await opened(page);
  await select(page, 'G3');
  await option(page, 'Undeveloped').focus();
  // Through None and back to Undeveloped, then on to By contract: one edit, where the keys rest.
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(option(page, 'By contract')).toBeChecked();
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await page.waitForTimeout(1000);
  expect(await revision(page)).toBe(2);
  // Enter makes the choice at once.
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('Enter');
  await expect.poll(() => marks(page, 'G3')).toEqual([]);
  expect(await revision(page)).toBe(3);
  // So does leaving the choice.
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Tab');
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
  await page.waitForTimeout(1000);
  expect(await revision(page)).toBe(4);
  // One undo step each.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => marks(page, 'G3')).toEqual([]);
  await expect.poll(() => revision(page)).toBe(5);
  // A click after the keys is the choice, not the option they passed.
  await option(page, 'None').focus();
  await page.keyboard.press('ArrowRight');
  await option(page, 'By contract').click();
  await expect.poll(() => marks(page, 'G3')).toEqual(['contract']);
  await page.waitForTimeout(1000);
  expect(await revision(page)).toBe(6);
  expect(await marks(page, 'G3')).toEqual(['contract']);
  // Leaving for the (?) in the legend, inside the group, makes the choice at
  // once too, before the keys' rest would at 800 ms (#1395). Focused first:
  // a press leaves the focus nowhere in WebKit.
  await option(page, 'By contract').focus();
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('Shift+Tab');
  await expect(page.getByTestId('element-support-tip').getByRole('button')).toBeFocused();
  await expect.poll(() => revision(page), { timeout: exactly(500) }).toBe(7);
  await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
});

test('a contract mark out of date on a supported goal keeps the choice, with a warning, to clear it', async ({ page }) => {
  await opened(page, CHECKS);
  // G1 is marked to be supported by contract and supported in its module (AF-GSN-020).
  await select(page, 'G1');
  await expect(option(page, 'By contract')).toBeChecked();
  await support(page).getByRole('button', { name: 'Warning about Support' }).click();
  await expect(await toggletipSaid(page.getByTestId('element-support-tip'))).toHaveText('Warning: It has support, so the mark is out of date.');
  await page.keyboard.press('Escape');
  // A supported goal is not undeveloped either: unavailable, saying why.
  await expect(option(page, 'Undeveloped')).toHaveAttribute('aria-disabled', 'true');
  await expect(option(page, 'Undeveloped')).toHaveAccessibleDescription('A supported element is not undeveloped.');
  await option(page, 'Undeveloped').click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'A supported element is not undeveloped.' })).toBeVisible();
  expect(await revision(page)).toBe(1);
  // None clears it, and the row goes with the mark.
  // From the keyboard: the row goes with the mark, and its focus with it.
  await option(page, 'None').focus();
  await page.keyboard.press('Space');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('To-be-supported-by-contract mark of G1 cleared.');
  await expect(support(page)).toHaveCount(0);
  // The focus the row had stays in the panel.
  await expect(page.getByTestId('element-properties')).toBeFocused();
});

test('By contract is unavailable on a counter goal, saying why', async ({ page }) => {
  await opened(page, 'challenges.sacm.xmi');
  // cg_scope challenges c_scope, and nothing supports it.
  await select(page, 'cg_scope');
  const contract = option(page, 'By contract');
  await expect(contract).toHaveAttribute('aria-disabled', 'true');
  await expect(contract).toHaveAccessibleDescription('A counter goal is not supported by contract.');
  // Chosen, it changes nothing and says why.
  const before = await revision(page);
  await contract.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'A counter goal is not supported by contract.' })).toBeVisible();
  await page.waitForTimeout(300);
  expect(await revision(page)).toBe(before);
  await expect(option(page, 'None')).toBeChecked();
  // Undeveloped is a counter goal's to have.
  await expect(option(page, 'Undeveloped')).toBeEnabled();
});

test('By contract is unavailable on a goal of a contract module, saying why', async ({ page }) => {
  // The contract sample, with a goal of its own in the contract module (GSN v3 Table 1:4-1: no contract mark there).
  const sample = readFileSync(fileURLToPath(new URL('../../testdata/sacm/contract.sacm.xmi', import.meta.url)), 'utf-8');
  const anchor = '<argumentElement xmi:type="sacm:Claim" xmi:id="away_required"';
  expect(sample).toContain(anchor);
  const file = sample.replace(anchor, `<argumentElement xmi:type="sacm:Claim" xmi:id="CG1"><name content="ContractGoal" /></argumentElement>\n    ${anchor}`);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?theme=light&lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: 'contract-goal.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(file) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^BrakingContract/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('contract_braking');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await select(page, 'CG1');
  const contract = option(page, 'By contract');
  await expect(contract).toHaveAttribute('aria-disabled', 'true');
  await expect(contract).toHaveAccessibleDescription('Not in a contract module.');
  // A press says why, and chooses nothing.
  await contract.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'Not in a contract module.' })).toBeVisible();
  await expect(contract).not.toBeChecked();
});

test('the choice speaks Japanese', async ({ page }) => {
  await opened(page, SAMPLE, 'ja');
  await select(page, 'G2');
  // The legend is seen and is the group's name, the (?) out of it.
  // DATUM joins the (?) to the word before it.
  await expect(support(page)).toHaveText('支持\u2060なし未展開契約による');
  await expect(support(page).getByRole('radiogroup')).toHaveAccessibleName('支持');
  await expect(page.getByTestId('element-support-tip').getByRole('button')).toHaveAccessibleName('支持について');
  await option(page, '未展開').check();
  await expect(popup(page)).toContainText('G2 を、契約による支持予定の印に代えて未展開にしました。');
  await expect(page.getByTestId('status-undo')).toHaveText('元に戻す');
});
