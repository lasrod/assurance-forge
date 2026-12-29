// Help (#1453, MB7 of docs/architecture/menu-bar.md): Open the Example, and
// About Assurance Forge…, a dialog with the version, the build, the maker,
// the source and the licences, the components' as the build listed them.

import { expect, test, type Page } from '@playwright/test';

const bar = (page: Page) => page.getByRole('menubar');
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function help(page: Page) {
  await bar(page).getByRole('menuitem', { name: 'Help' }).click();
}

test('Help ▸ Explore an example opens it', async ({ page }) => {
  await page.goto('/');
  await help(page);
  await page.getByRole('menu').getByRole('menuitem', { name: 'Explore an example' }).click();
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
});

test('Help ▸ Keyboard Shortcuts lists the diagram’s keys, and the keys do what it says', async ({ page }) => {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await help(page);
  await page.getByRole('menu').getByRole('menuitem', { name: 'Keyboard Shortcuts…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Keyboard shortcuts' });
  await expect(dialog.getByRole('region', { name: 'Move in the diagram' })).toBeVisible();
  const keysOf = (words: string) => dialog.locator('.datum-property-row').filter({ has: page.getByText(words, { exact: true }) }).locator('dd');
  await expect(keysOf('Next element')).toHaveText('↓');
  await expect(keysOf('Clear the selection')).toHaveText('Esc');
  await expect(keysOf('Go to the menu bar')).toHaveText('F10');
  // A browser keeps Ctrl+N for itself: New Case's key is the desktop's.
  await expect(dialog.getByText('New Case', { exact: true })).toHaveCount(0);
  // The web application saves by a download, with no Save As in its File menu.
  await expect(dialog.getByText('Save', { exact: true })).toBeVisible();
  await expect(dialog.getByText('Save As', { exact: true })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  // What it says of two of them.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ArrowDown');
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
});

test('Keyboard Shortcuts fits a narrow window, its keys beside or under their words', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/?lang=ja');
  await bar(page).getByRole('menuitem', { name: 'ヘルプ' }).click();
  await page.getByRole('menu').getByRole('menuitem', { name: 'キーボードショートカット…' }).click();
  const dialog = page.getByRole('dialog', { name: 'キーボードショートカット' });
  await expect(dialog).toBeVisible();
  // Every key is inside the dialog, and none of its text is cut or runs over.
  const over = await dialog.evaluate((element) => {
    const edge = element.getBoundingClientRect().right;
    return [...element.querySelectorAll('.datum-property-row dt, .datum-property-row dd, .datum-property-row dd *')]
      .filter((each) => each.getBoundingClientRect().right > edge || each.scrollWidth > each.clientWidth + 1)
      .map((each) => each.textContent);
  });
  expect(over).toEqual([]);
  expect(await dialog.evaluate((element) => element.getBoundingClientRect().right)).toBeLessThanOrEqual(320);
});

test('Help ▸ About shows the version, the maker, the source and the components’ licences', async ({ page }) => {
  await page.goto('/');
  await help(page);
  await page.getByRole('menu').getByRole('menuitem', { name: 'About Assurance Forge…' }).click();
  const dialog = page.getByRole('dialog', { name: 'About Assurance Forge' });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText('Jesper Brännström');
  await expect(dialog.locator('a[href="https://github.com/lasrod/assurance-forge"]')).toBeVisible();
  // The build's list, read as the dialog opens: React among the interface's
  // components, with its licence's text; the desktop's own are the desktop's.
  const components = dialog.getByRole('button', { name: 'Licences of its components' });
  await expect(components).toBeVisible();
  await components.click();
  const react = dialog.locator('summary', { hasText: /^react \S+ · MIT$/ });
  await expect(react).toBeVisible();
  await react.click();
  await expect(dialog.locator('details[open] pre')).toContainText('Permission is hereby granted');
  await expect(dialog.getByRole('button', { name: /desktop application/ })).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Close' }).click();
  await expect(dialog).toBeHidden();
});

test('Help is ヘルプ in Japanese, and About is reached by its letter', async ({ page }) => {
  await page.goto('/?lang=ja');
  await bar(page).getByRole('menuitem', { name: 'ヘルプ' }).click();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Assurance Forge について…' })).toBeVisible();
});

for (const language of ['en', 'ja'] as const) {
  test(`the first-case guide is available without opening a file and fits 320 px (${language})`, async ({ page }) => {
    const ja = language === 'ja';
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/?lang=' + language);
    await expect(page.getByTestId('welcome')).toBeVisible();
    await bar(page).getByRole('menuitem', { name: ja ? 'ヘルプ' : 'Help' }).click();
    const title = ja ? 'はじめてのケース' : 'Your first case';
    const item = page.getByRole('menuitem', { name: title + '…' });
    await expect(item).toBeVisible();
    await item.press('Enter');
    const guide = page.getByRole('dialog', { name: title });
    await expect(guide.getByRole('listitem')).toHaveCount(6);
    await expect(guide).toContainText(ja ? '戦略を追加' : 'Add Strategy');
    await expect(guide).toContainText('KT-04');
    await expect(guide).toContainText(ja ? '「支持」で「未展開」を選びます' : 'choose Undeveloped under Support');
    await expect(guide).toContainText(ja ? '図の上の「概要」' : 'Find G3 in Overview, above the diagram');
    await expect(guide).toContainText(ja ? 'ダウンロード' : 'download');
    await expect(guide).toContainText(ja ? '復旧' : 'recovery');
    expect(await guide.evaluate((element) => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(1);
    await page.keyboard.press('Escape');
    await expect(guide).toBeHidden();
    await expect(page.getByTestId('welcome')).toBeVisible();
    expect((await hook(page))?.revision ?? null).toBeNull();
  });
}

test('reading the first-case guide leaves a case open and unchanged', async ({ page }) => {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await help(page);
  await page.getByRole('menuitem', { name: 'Your first case…' }).click();
  const guide = page.getByRole('dialog', { name: 'Your first case' });
  await guide.getByRole('button', { name: 'Close', exact: true }).click();
  await expect(guide).toBeHidden();
  expect((await hook(page))?.revision).toBe(1);
  expect((await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
});
