// View ▸ Panels (CS11 as amended on 4 December 2026): every panel, Claims and
// evidence among them, checked while it is on and unchecked while it is off.
// Off, a panel is not in the workspace at all, tab and rail; on again, it is
// back in its dock, shown and chosen. The checks say which panels are on, not
// which tab is chosen, and are kept for the user, never in a file.

import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, sample = 'sacm_example_core_argument.sacm.xmi', query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

const viewMenu = (page: Page) => page.getByRole('menuitem', { name: 'View', exact: true });
const panelsGroup = (page: Page) => page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' });
const check = (page: Page, name: string) => panelsGroup(page).getByRole('menuitemcheckbox', { name, exact: true });
const tab = (page: Page, name: string | RegExp) => page.getByRole('tab', { name });
const stored = (page: Page) => page.evaluate(() => localStorage.getItem('assurance-forge.panels.v1'));

const ALL = ['Find', 'Case Explorer', 'Argument Navigator', 'Element Properties', 'Problems', 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns', 'Claims and evidence', 'Legend'];
/** Off until the user turns them on (CS11; #1320). */
const OFF = ['Find', 'Claims and evidence', 'Legend'];

/** The panels View ▸ Panels has checked, read from the menu, which is closed again. */
async function checked(page: Page): Promise<string[]> {
  await viewMenu(page).click();
  await expect(panelsGroup(page)).toBeVisible();
  const items = panelsGroup(page).getByRole('menuitemcheckbox');
  const names = await items.allTextContents();
  const states = await items.evaluateAll((each) => each.map((item) => item.getAttribute('aria-checked')));
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  return names.filter((_, index) => states[index] === 'true');
}

/** Checks or unchecks a panel in View ▸ Panels, as the user does. */
async function toggle(page: Page, name: string) {
  await viewMenu(page).click();
  await check(page, name).click();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

/** The bottom dock opened from its rail, its tabs showing. */
async function openBottom(page: Page) {
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  await expect(tab(page, 'Evidence')).toHaveAttribute('aria-selected', 'true');
}

test('on a fresh profile every panel is on but Claims and evidence and the Legend, in one Panels section', async ({ page }) => {
  await opened(page);
  await viewMenu(page).click();
  await expect(panelsGroup(page).getByRole('menuitemcheckbox')).toHaveText(ALL);
  await expect(page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Optional panels' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  expect(await checked(page)).toEqual(ALL.filter((name) => !OFF.includes(name)));
  await openBottom(page);
  await expect(page.getByRole('tab')).toHaveText([/^Problems/, 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns']);
  // A choice not made is not written.
  expect(await stored(page)).toBeNull();
});

test('choosing another tab, or closing a dock, leaves the checks alone', async ({ page }) => {
  await opened(page);
  const on = ALL.filter((name) => !OFF.includes(name));
  // The bottom dock starts closed: its panels are on all the same.
  expect(await checked(page)).toEqual(on);
  await openBottom(page);
  await tab(page, 'Glossary').click();
  await expect(tab(page, 'Glossary')).toHaveAttribute('aria-selected', 'true');
  expect(await checked(page)).toEqual(on);
  await tab(page, /^Problems/).click();
  expect(await checked(page)).toEqual(on);
  // Hidden by its own Hide, Element Properties is on still.
  await page.getByRole('button', { name: 'Hide element properties' }).click();
  await expect(page.getByTestId('element-properties')).toHaveCount(0);
  expect(await checked(page)).toEqual(on);
});

test('unchecked, a panel goes, tab and all; checked again, it comes back in its dock, shown and chosen', async ({ page }) => {
  await opened(page);
  await openBottom(page);
  await toggle(page, 'Glossary');
  await expect(tab(page, 'Glossary')).toHaveCount(0);
  await expect(page.getByRole('tab')).toHaveText([/^Problems/, 'Evidence', 'Guidelines', 'Review', 'Patterns']);
  expect(await checked(page)).not.toContain('Glossary');
  // Closed, its dock's rail does not offer it either.
  await page.getByRole('button', { name: /^Hide problems, evidence, guidelines, review and patterns$/ }).click();
  await expect(page.getByRole('button', { name: 'Glossary', exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Evidence', exact: true })).toBeVisible();
  // Checked again: back where it was, its dock open and its tab chosen.
  await toggle(page, 'Glossary');
  await expect(page.getByRole('tab')).toHaveText([/^Problems/, 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns']);
  await expect(tab(page, 'Glossary')).toHaveAttribute('aria-selected', 'true');
  expect(await checked(page)).toContain('Glossary');
});

test('a dock whose panels are all off goes, and comes back with the first turned on', async ({ page }) => {
  await opened(page);
  await expect(page.getByRole('tree', { name: 'Case Explorer' })).toBeVisible();
  await toggle(page, 'Case Explorer');
  await expect(page.getByRole('tree', { name: 'Case Explorer' })).toHaveCount(0);
  // The dock is named for what is left in it.
  await expect(page.getByRole('button', { name: 'Hide argument navigator' })).toBeVisible();
  await toggle(page, 'Argument Navigator');
  await expect(page.getByRole('tree', { name: 'Argument Navigator' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /argument navigator|case explorer/i })).toHaveCount(0);
  // The diagram is the centre, not a panel: it stays.
  await expect(page.getByRole('tree', { name: 'GSN diagram' })).toBeVisible();
  await toggle(page, 'Argument Navigator');
  await expect(page.getByRole('tree', { name: 'Argument Navigator' })).toBeVisible();
  await expect(page.getByRole('tree', { name: 'Case Explorer' })).toHaveCount(0);
});

test('the panels on and off are kept for the user across a reload', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Glossary');
  await toggle(page, 'Claims and evidence');
  expect(JSON.parse((await stored(page)) ?? 'null')).toEqual({ glossary: false, cse: true });
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  expect(await checked(page)).toEqual(ALL.filter((name) => name !== 'Glossary' && name !== 'Legend' && name !== 'Find'));
  await expect(tab(page, 'Claims and evidence')).toHaveCount(1);
  await expect(tab(page, 'Glossary')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Glossary', exact: true })).toHaveCount(0);
});

test('opening something in a panel that is off turns it on', async ({ page }) => {
  await opened(page, 'problems-registers.sacm.xmi');
  await expect(page.getByRole('button', { name: /^Problems/ })).toBeVisible();
  await toggle(page, 'Problems');
  await expect(tab(page, /^Problems/)).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^Problems/ })).toHaveCount(0);
  // The status bar's counts open the Problems panel: on again, and shown.
  await page.getByTestId('problem-counts').click();
  await expect(page.getByRole('listbox', { name: 'Problems' })).toBeVisible();
  await expect(tab(page, /^Problems/)).toHaveAttribute('aria-selected', 'true');
  expect(await checked(page)).toContain('Problems');
});

test('a click on an ACP with a description, with Element Properties off, turns it on and shows the description', async ({ page }) => {
  await opened(page, 'acps.sacm.xmi');
  await toggle(page, 'Element Properties');
  await expect(page.getByTestId('element-properties')).toHaveCount(0);
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const acp = state.diagram!.diagram.edges.flatMap((edge) => edge.acps).find((candidate) => candidate.claim === 'ACP1')!;
  const view = state.viewport!;
  await page.mouse.click(
    box.x + (acp.square.x + acp.square.width / 2) * view.scale + view.offsetX,
    box.y + (acp.square.y + acp.square.height / 2) * view.scale + view.offsetY,
  );
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await expect(page.getByTestId('element-statement')).toHaveValue(/HAZOP of the final design/);
  expect(await checked(page)).toContain('Element Properties');
});

test('a counter goal added with Element Properties off turns it on, its name ready to type', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Element Properties');
  await expect(page.getByTestId('element-properties')).toHaveCount(0);
  const canvas = page.locator('canvas.af-canvas');
  const box = (await canvas.boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_sub_1')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  await (await subItem(page.getByRole('menu'), 'Challenge', 'Counter Goal')).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-name')).toBeFocused();
  expect(await checked(page)).toContain('Element Properties');
});

test('in Japanese: the menu and the docks’ names follow the panels on', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi', '&lang=ja');
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  const group = page.getByRole('menu', { name: '表示' }).getByRole('group', { name: 'パネル' });
  await expect(group.getByRole('menuitemcheckbox', { name: '主張と証拠', exact: true })).toHaveAttribute('aria-checked', 'false');
  await group.getByRole('menuitemcheckbox', { name: '用語集', exact: true }).click();
  await expect(group.getByRole('menuitemcheckbox', { name: '用語集', exact: true })).toHaveAttribute('aria-checked', 'false');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: '用語集', exact: true })).toHaveCount(0);
});
