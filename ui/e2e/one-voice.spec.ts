// One voice per event (#990): what an action says reaches a screen reader
// once. A popup at the control and the status line show the same sentence,
// and the proposal banner shows a preview started that the status line says;
// only one of them is a live region that says it.

import { expect, test, type Page } from '@playwright/test';
import { announced, announcedCount, recordAnnouncements } from './announcements';
import { consequence } from './patterns';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, sample: string) {
  await recordAnnouncements(page);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Clicks a node's centre, as drawn. */
async function clickNode(page: Page, id: string, button: 'left' | 'right' = 'left') {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, { button });
}

/** Opens a node's menu by a right-click on its centre. */
async function menuOf(page: Page, id: string) {
  await clickNode(page, id, 'right');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** Waits a few frames, so what a change makes the page say has been recorded. */
async function settled(page: Page) {
  await page.evaluate(() => new Promise((done) => setTimeout(done, 500)));
}

test('a removal said at the node and in the status line is announced once', async ({ page }) => {
  await opened(page, 'removal-described.sacm.xmi');
  const said = 'Goal G3 removed. The relationship to G1 keeps its description, which may still name what was removed.';
  const menu = await menuOf(page, 'G3');
  const from = await announcedCount(page);
  await menu.getByRole('menuitem', { name: 'Remove' }).click();
  // Both show it: the popup at the node, and the status line with Undo.
  await expect(consequence(page)).toContainText(said);
  await expect(status(page)).toHaveText(said);
  await settled(page);
  const heard = (await announced(page, from)).filter((each) => each.text.includes('G3 removed'));
  expect(heard.map((each) => each.text)).toEqual([said]);
});

test('a mark Element Properties says at its control and in the status line is announced once', async ({ page }) => {
  await opened(page, 'modular-public.sacm.xmi');
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^Steering / }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_steering');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await clickNode(page, 'SG1');
  await expect.poll(async () => (await hook(page)).selected).toBe('SG1');
  await settled(page);
  const said = 'SG1 made public: Steering now shares only its public elements.';
  const from = await announcedCount(page);
  // Steering had no interface: the popup at the checkbox says it has one now (MX16, UT3).
  await page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' }).check();
  await expect(consequence(page)).toContainText(said);
  await expect(status(page)).toHaveText(said);
  await settled(page);
  const heard = (await announced(page, from)).filter((each) => each.text.includes('made public'));
  expect(heard.map((each) => each.text)).toEqual([said]);
  // Closed, the popup leaves the status line showing it, still not said again.
  await page.keyboard.press('Escape');
  await expect(consequence(page)).toBeHidden();
  await expect(status(page)).toHaveText(said);
  await settled(page);
  expect((await announced(page, from)).filter((each) => each.text.includes('made public'))).toHaveLength(1);
  // Not said, it is still what the status line's Undo undoes.
  await expect(page.getByTestId('status-undo')).toHaveAccessibleDescription(said);
});

test('an edit no popup says is announced by the status line', async ({ page }) => {
  await opened(page, 'removal-described.sacm.xmi');
  const menu = await menuOf(page, 'G6');
  const from = await announcedCount(page);
  // Refused, as G6 is a premise of a declared inference: the status line alone says why.
  await menu.getByRole('menuitem', { name: 'Remove' }).click();
  await expect(status(page)).toContainText('is declared assumed');
  await settled(page);
  const heard = (await announced(page, from)).filter((each) => each.text.includes('is declared assumed'));
  expect(heard).toHaveLength(1);
});

/** Files F1 on G3, citing CL.1. */
async function fileOnG3(page: Page) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /G3/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

test('a proposal preview starting is announced once, by the status line', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await fileOnG3(page);
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await settled(page);
  const from = await announcedCount(page);
  await page.getByTestId('review-propose').click();
  const banner = page.getByTestId('proposal-banner');
  // The banner still shows it, for whoever looks.
  await expect(banner).toContainText('Previewing P1 · for finding F1');
  await expect(status(page)).toHaveText('Previewing proposal P1: your edits go into it, not the case.');
  await settled(page);
  const heard = (await announced(page, from)).filter((each) => /Previewing/.test(each.text));
  expect(heard.map((each) => each.text)).toEqual(['Previewing proposal P1: your edits go into it, not the case.']);
});
