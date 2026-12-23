// Mark Defeated and Clear Defeat from a node's and a line's menu (W87, W88;
// G6 of the challenges plan): offered beside the challenges, unavailable
// with its reason where it cannot be marked (DF5, DF6), each one undo step,
// in English and Japanese. Screenshots for the pull request go to
// test-results/defeat-g6/, which is not committed.

import { expect, test, type Page } from '@playwright/test';
import { menuReason, subItem } from './patterns';
import { wholeCase } from './wholeCase';

const SAMPLE = 'defeat.sacm.xmi';
const SHOTS = 'test-results/defeat-g6';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** A diagram point on the page. */
async function onPage(page: Page, point: { x: number; y: number }) {
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

/** Right-clicks the node `id` and answers its menu. */
async function nodeMenu(page: Page, id: string) {
  const bounds = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const at = await onPage(page, { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 });
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** Right-clicks the line of `relationship` on its last segment, its own. */
async function lineMenu(page: Page, relationship: string, name: string) {
  const edge = (await hook(page)).diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship)!;
  const [a, b] = edge.points.slice(-2);
  const at = await onPage(page, { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 });
  await page.mouse.click(at.x, at.y, { button: 'right' });
  expect((await hook(page)).selected).toBe(`${edge.relationship} ${edge.from} ${edge.to}`);
  const menu = page.getByRole('menu', { name });
  await expect(menu).toBeVisible();
  return menu;
}

/** The nodes drawn with the cross. */
async function crossedNodes(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.filter((node) => node.decorators.some((decorator) => decorator.type === 'defeated')).map((node) => node.id);
}

/** The relationships whose line is drawn with the cross. */
async function crossedLines(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.edges.filter((edge) => edge.cross).map((edge) => edge.relationship);
}

test('a node: Clear Defeat and Mark Defeated from its menu, each one undo step', async ({ page, browserName }) => {
  await opened(page);
  expect(await crossedNodes(page)).toContain('G2');
  // G2 is defeated, and CG1 challenges it: Clear Defeat, after the challenges under Challenge ▸ (#1450).
  let menu = await nodeMenu(page, 'G2');
  const clear = await subItem(menu, 'Challenge', 'Clear Defeat');
  await expect(clear).toBeVisible();
  await expect(clear).not.toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByRole('menu', { name: 'Challenge', exact: true }).getByRole('menuitem')).toHaveText([/^Counter Goal$/, /^Counter Evidence$/, /^Clear Defeat/]);
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/node-menu-clear-en.png` });
  await clear.click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Defeat of G2 cleared.');
  expect(await crossedNodes(page)).not.toContain('G2');

  // Cleared, it is offered again: G2 is still challenged.
  menu = await nodeMenu(page, 'G2');
  await (await subItem(menu, 'Challenge', 'Mark Defeated')).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toContainText('G2 marked defeated.');
  expect(await crossedNodes(page)).toContain('G2');

  // Each undo takes one back.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);
  expect(await crossedNodes(page)).not.toContain('G2');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(5);
  expect(await crossedNodes(page)).toContain('G2');
});

test('a node no challenge targets, or that SACM 2.3 cannot declare defeated, says why', async ({ page, browserName }) => {
  await opened(page);
  // DF6: nothing challenges G1.
  let menu = await nodeMenu(page, 'G1');
  let item = await subItem(menu, 'Challenge', 'Mark Defeated');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Nothing challenges it');
  const { shown } = await menuReason(item);
  await item.click({ force: true });
  await expect(shown).toBeVisible();
  await expect(shown).toHaveText('Nothing challenges it');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/node-menu-unavailable-en.png` });
  // The reason, Challenge ▸ (#1450), then the menu.
  const closeAll = async () => {
    for (let presses = 0; presses < 3 && (await page.getByRole('menu').count()) > 0; presses++) await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);
  };
  await page.keyboard.press('Escape');
  await closeAll();
  expect(await revision(page)).toBe(1);

  // DF5: a Strategy, whose inference is marked on the line into it, and a
  // Solution (gap row 3).
  menu = await nodeMenu(page, 'S1');
  item = await subItem(menu, 'Challenge', 'Mark Defeated');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('On the line into the Strategy');
  await closeAll();
  menu = await nodeMenu(page, 'Sn1');
  item = await subItem(menu, 'Challenge', 'Mark Defeated');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('SACM 2.3 cannot hold its defeat');
  await closeAll();

  // DF7: an away goal shows the cited goal's defeat, cleared there.
  menu = await nodeMenu(page, 'AG2');
  item = await subItem(menu, 'Challenge', 'Clear Defeat');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await closeAll();
  expect(await revision(page)).toBe(1);
});

test('a line: Clear Defeat and Mark Defeated from its menu, and why not where it cannot', async ({ page, browserName }) => {
  await opened(page);
  expect(await crossedLines(page)).toContain('I2');
  // I2 is defeated, and CSn1 challenges it.
  let menu = await lineMenu(page, 'I2', 'Line');
  const clear = menu.getByRole('menuitem', { name: 'Clear Defeat' });
  await expect(clear).not.toHaveAttribute('aria-disabled', 'true');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/line-menu-clear-en.png` });
  await clear.click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('Defeat of the line from G1 to G4 cleared.');
  expect(await crossedLines(page)).not.toContain('I2');
  menu = await lineMenu(page, 'I2', 'Line');
  await menu.getByRole('menuitem', { name: 'Mark Defeated' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toContainText('Line from G1 to G4 marked defeated.');
  expect(await crossedLines(page)).toContain('I2');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);
  expect(await crossedLines(page)).not.toContain('I2');

  // X2, A1's context line: nothing challenges it (DF6).
  menu = await lineMenu(page, 'X2', 'Line');
  const item = menu.getByRole('menuitem', { name: 'Mark Defeated' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  const { shown } = await menuReason(item);
  await item.click({ force: true });
  await expect(shown).toHaveText('Nothing challenges it');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/line-menu-unavailable-en.png` });
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  expect(await revision(page)).toBe(4);
});

test('in Japanese: the items, the reason and the status', async ({ page, browserName }) => {
  await opened(page, 'ja');
  let menu = await nodeMenu(page, 'G1');
  const item = await subItem(menu, '異議', '反駁済みにする');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  const { shown } = await menuReason(item);
  await item.click({ force: true });
  await expect(shown).toHaveText('異議が唱えられていません');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/node-menu-unavailable-ja.png` });
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);

  menu = await nodeMenu(page, 'G2');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/node-menu-clear-ja.png` });
  await (await subItem(menu, '異議', '反駁済みの印を外す')).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('G2 の反駁済みの印を外しました。');

  menu = await lineMenu(page, 'I2', '線');
  if (browserName === 'chromium') await page.screenshot({ path: `${SHOTS}/line-menu-clear-ja.png` });
  await menu.getByRole('menuitem', { name: '反駁済みの印を外す' }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toContainText('G1 から G4 への線の反駁済みの印を外しました。');
});
