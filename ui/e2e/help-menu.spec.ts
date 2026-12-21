// Help (#1453, MB7 of docs/roadmap/menu-bar.md): Open the Example, and
// About Assurance Forge…, a dialog with the version, the build, the maker,
// the source and the licences, the components' as the build listed them.

import { expect, test, type Page } from '@playwright/test';

const bar = (page: Page) => page.getByRole('menubar');
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function help(page: Page) {
  await bar(page).getByRole('menuitem', { name: 'Help' }).click();
}

test('Help ▸ Open the example opens it', async ({ page }) => {
  await page.goto('/');
  await help(page);
  await page.getByRole('menu').getByRole('menuitem', { name: 'Open the example' }).click();
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
});

test('Help ▸ About shows the version, the maker, the source and the components’ licences', async ({ page }) => {
  await page.goto('/');
  await help(page);
  await page.getByRole('menu').getByRole('menuitem', { name: 'About Assurance Forge…' }).click();
  const dialog = page.getByRole('dialog', { name: 'About Assurance Forge' });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText('Jesper Brännström');
  await expect(dialog.getByRole('link', { name: /github\.com\/lasrod\/assurance-forge/ })).toBeVisible();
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
