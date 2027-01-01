// An unavailable menu item says why when it is chosen (UT5 of
// docs/roadmap/ui-text.md), not in a line under its name: beside the menu,
// the menu staying open, said to a screen reader; on hover too. In the menu
// bar and in a context menu. And the status line's Undo beside what any
// edit did (UT3).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { menuReason } from './patterns';
import { wait } from './waits';

const CORE = 'sacm_example_core_argument.sacm.xmi';
const MODULAR = 'modular.sacm.xmi';
/** DATUM's tooltip delay, and some. */
const HOVER_MS = 600;

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const explorer = (page: Page) => page.getByRole('tree', { name: /^(Case Explorer|ケースエクスプローラー)$/ });
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** File ▸ Export open while a proposal is previewed: its items are unavailable. */
async function exportWhilePreviewing(page: Page) {
  await opened(page, CORE);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  return page.getByRole('menuitem', { name: 'Diagram as SVG…' });
}

/** Whether `reason` is beside the menu `item` is in, level with the item. */
async function beside(item: Locator, reason: Locator) {
  const row = (await item.boundingBox())!;
  const menu = (await item.locator('xpath=ancestor::*[contains(@class, "datum-popover")][1]').boundingBox())!;
  const tip = (await reason.boundingBox())!;
  const outside = tip.x >= menu.x + menu.width - 1 || tip.x + tip.width <= menu.x + 1;
  return outside && Math.abs(tip.y - row.y) < 2;
}

test.describe('an unavailable menu item (UT5)', () => {
  test('in the menu bar: no line under it; chosen, it says why beside the menu, which stays open, and is announced', async ({ page }) => {
    const item = await exportWhilePreviewing(page);
    const previewed = (await hook(page))?.revision;
    const why = 'Not while previewing a proposal';
    await expect(item).toHaveAttribute('aria-disabled', 'true');
    await expect(item.locator('[slot="label"]')).toHaveText('Diagram as SVG…');
    await expect(item).toHaveAccessibleDescription(why);
    const { shown, said } = await menuReason(item);
    await expect(shown).toBeHidden();
    await expect(said).toHaveText('');
    // A click: the reason beside the menu, said politely, nothing exported.
    await item.click({ force: true });
    await expect(shown).toBeVisible();
    await expect(shown).toHaveText(why);
    await expect(said).toHaveText(why);
    expect(await beside(item, shown)).toBe(true);
    await expect(item).toBeVisible();
    // Escape closes the reason first, and the menu stays open.
    await page.keyboard.press('Escape');
    await expect(shown).toBeHidden();
    await expect(item).toBeVisible();
    // From the keyboard: Enter, then Space.
    await item.focus();
    await page.keyboard.press('Enter');
    await expect(shown).toBeVisible();
    await expect(said).toHaveText(why);
    await page.keyboard.press('Escape');
    await expect(shown).toBeHidden();
    await page.keyboard.press(' ');
    await expect(shown).toBeVisible();
    // The focus moving to the next item closes it; that one is unavailable too, and says why after a rest.
    // By the keyboard: a pointer that jumps onto another item while the keyboard leads does not
    // move the focus (React Aria's menus), though one that moves across the menu does.
    const next = page.getByRole('menuitem', { name: 'Interactive Diagram…' });
    await page.keyboard.press('ArrowDown');
    await expect(next).toBeFocused();
    const nextReason = await menuReason(next);
    // The same words: one tip, now beside the next item.
    await expect.poll(() => beside(next, nextReason.shown), { timeout: wait(HOVER_MS * 3) }).toBe(true);
    await expect(page.locator('.datum-tooltip')).toHaveCount(1);
    // Focused, not chosen: nothing is announced.
    await expect(nextReason.said).toHaveText('');
    expect((await hook(page))?.revision).toBe(previewed);
  });

  test('in the Case Explorer’s menu: Remove Module and New Module Inside… say why, in English and Japanese', async ({ page }) => {
    await opened(page, MODULAR);
    await row(page, 'Vehicle Argument').click({ button: 'right' });
    const menu = page.getByRole('menu', { name: 'Case Explorer: Vehicle' });
    // No line under any item.
    await expect(menu.getByRole('menuitem').locator('[slot="label"]')).toHaveText(['New Module…', 'New Module Inside…', 'New Contract Module…', 'New Glossary…', 'Rename Module…', 'Remove Module']);
    const remove = menu.getByRole('menuitem', { name: 'Remove Module' });
    await remove.click({ force: true });
    const removal = await menuReason(remove);
    await expect(removal.shown).toHaveText('Not empty');
    await expect(removal.said).toHaveText('Not empty');
    await expect(menu).toBeVisible();
    // One at a time: the other's reason closes this one.
    const inside = menu.getByRole('menuitem', { name: 'New Module Inside…' });
    await inside.click({ force: true });
    const holds = await menuReason(inside);
    await expect(holds.shown).toHaveText('Holds an argument');
    await expect(removal.shown).toBeHidden();
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await expect(menu).toBeHidden();
    expect((await hook(page))?.revision).toBe(1);

    await opened(page, MODULAR, 'ja');
    await row(page, 'Vehicle 論証').click({ button: 'right' });
    const ja = page.getByRole('menu', { name: 'ケースエクスプローラー: Vehicle' });
    const removeJa = ja.getByRole('menuitem', { name: 'モジュールを削除' });
    await removeJa.click({ force: true });
    await expect((await menuReason(removeJa)).shown).toHaveText('空ではありません');
    const insideJa = ja.getByRole('menuitem', { name: '中に新しいモジュール…' });
    await insideJa.click({ force: true });
    await expect((await menuReason(insideJa)).shown).toHaveText('論証があります');
  });

  test('Undo and Redo with nothing to do are unavailable, with no line under them', async ({ page }) => {
    await opened(page, CORE);
    await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
    const edit = page.getByRole('menu', { name: 'Edit' });
    const undo = edit.getByRole('menuitem', { name: /^Undo/ });
    await expect(undo).toHaveAttribute('aria-disabled', 'true');
    await expect(undo).not.toContainText('Nothing to undo');
    await expect(edit.getByRole('menuitem', { name: /^Redo/ })).not.toContainText('Nothing to redo');
    await page.keyboard.press('Escape');
  });
});

test.describe('the status line’s Undo (UT3)', () => {
  test('is beside what any edit did, takes it back, and goes with the next message', async ({ page }) => {
    await opened(page, CORE);
    const node = (await hook(page)).diagram!.diagram.nodes[0]!.id;
    await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
    await expect.poll(async () => (await hook(page)).selected).toBe(node);
    const name = page.getByTestId('element-name');
    const before = await name.inputValue();
    await name.fill('Renamed');
    await name.press('Enter');
    await expect.poll(async () => (await hook(page))?.revision).toBe(2);
    await expect(status(page)).toHaveText('Name changed.');
    const undo = page.getByTestId('status-undo');
    await expect(undo).toHaveText('Undo');
    await undo.click();
    await expect(name).toHaveValue(before);
    await expect(status(page)).toHaveText('Undone: Name changed.');
    await expect(undo).toHaveCount(0);
    // Redo is no edit of its own: no Undo beside it.
    await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
    await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: /^Redo/ }).click();
    await expect(status(page)).toHaveText('Redone: Name changed.');
    await expect(undo).toHaveCount(0);
  });

  test('is in Japanese too', async ({ page }) => {
    await opened(page, CORE, 'ja');
    await page.getByRole('tree', { name: '論証ナビゲーター' }).getByRole('treeitem').first().click();
    const name = page.getByTestId('element-name');
    await name.fill('改名');
    await name.press('Enter');
    await expect.poll(async () => (await hook(page))?.revision).toBe(2);
    await expect(page.getByTestId('status-undo')).toHaveText('元に戻す');
  });
});
