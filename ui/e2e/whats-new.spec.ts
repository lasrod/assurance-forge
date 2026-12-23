// The changelog in the application (#1577): from the version in the menu bar
// and from Help, the build's own, with no connection too. The build under
// test holds what changes/ and CHANGELOG.md hold, so the tests say what is in
// a changelog of their own where the words matter.

import { expect, test, type Page } from '@playwright/test';

const version = (page: Page) => page.getByRole('banner').getByTestId('build');
const dialog = (page: Page) => page.getByRole('dialog', { name: /^(What’s new|更新内容)$/ });
const release = (page: Page, name: string | RegExp) => dialog(page).getByRole('button', { name });

const text = (value: string) => ({ type: 'text', text: value });
const CHANGELOG = {
  releases: [
    { version: '', date: '', about: [], groups: [{ name: 'Added', entries: [[text('A next thing.')]] }] },
    {
      version: '0.6.0',
      date: '2026-12-23',
      about: [],
      groups: [{ name: 'Fixed', entries: Array.from({ length: 40 }, (_, at) => [{ type: 'strong', parts: [text(`Lead ${at}`)] }, text(' goes on <b>as text</b> ('), { type: 'link', text: '#1577', href: 'https://github.com/lasrod/assurance-forge/issues/1577' }, text(').')]) }],
    },
  ],
};
const given = (page: Page) => page.context().route('**/changelog.json', (route) => route.fulfill({ json: CHANGELOG }));

test('the version opens the build’s own changelog, its first release open, and takes the focus back', async ({ page }) => {
  await page.goto('/?lang=en');
  await expect(version(page)).toHaveAccessibleDescription('What’s new');
  await version(page).click();
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByRole('heading', { level: 3 }).last()).toHaveAccessibleName('0.4.0-alpha.1 · 2026-12-11');
  await expect(dialog(page).getByRole('heading', { level: 3, name: '0.6.0 · 2026-12-23' })).toHaveCount(1);
  const open = dialog(page).locator('button[aria-expanded="true"]');
  await expect(open).toHaveCount(1);
  await expect(dialog(page).locator('button[aria-expanded]').first()).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(version(page)).toBeFocused();
});

test('Help opens it too; what is not yet released is first, a closed release opens, and it starts anew', async ({ page }) => {
  await given(page);
  await page.goto('/?lang=en');
  const help = page.getByRole('menubar').getByRole('menuitem', { name: 'Help' });
  await help.click();
  await page.getByRole('menuitem', { name: 'What’s New…' }).click();
  await expect(release(page, 'Not yet released')).toHaveAttribute('aria-expanded', 'true');
  const older = release(page, '0.6.0 · 2026-12-23');
  await expect(older).toHaveAttribute('aria-expanded', 'false');
  await older.click();
  await expect(older).toHaveAttribute('aria-expanded', 'true');
  await expect(dialog(page).getByText('goes on <b>as text</b>').first()).toBeVisible();
  const link = dialog(page).getByRole('link', { name: /^#1577/ }).first();
  await expect(link).toHaveAttribute('href', 'https://github.com/lasrod/assurance-forge/issues/1577');
  await expect(link).toHaveAttribute('rel', /noopener/);
  await page.keyboard.press('Escape');
  await expect(help).toBeFocused();
  await version(page).click();
  await expect(older).toHaveAttribute('aria-expanded', 'false');
});

test('it was read when the start was over, so it shows with no connection', async ({ page, context }) => {
  const read = page.waitForResponse('**/changelog.json');
  await page.goto('/?lang=en');
  await (await read).finished();
  await context.setOffline(true);
  await version(page).click();
  await expect(dialog(page).getByRole('heading', { level: 3 }).first()).toBeVisible();
});

test('the keyboard scrolls it as it opens', async ({ page }) => {
  await given(page);
  await page.setViewportSize({ width: 1280, height: 500 });
  await page.goto('/?lang=en');
  await version(page).click();
  await release(page, '0.6.0 · 2026-12-23').click();
  const last = dialog(page).getByText('Lead 39');
  await expect(last).not.toBeInViewport();
  await page.keyboard.press('End');
  await expect(last).toBeInViewport();
});

test('in Japanese its own words are Japanese and the changelog’s marked English; a narrow window cuts nothing', async ({ page }) => {
  await given(page);
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/?lang=ja');
  await version(page).click();
  await expect(release(page, '未リリース')).toHaveAttribute('aria-expanded', 'true');
  await expect(dialog(page).getByRole('heading', { level: 4, name: '追加' })).toBeVisible();
  await expect(dialog(page).getByText('A next thing.')).toHaveAttribute('lang', 'en');
  await release(page, '0.6.0 · 2026-12-23').click();
  const over = await dialog(page).evaluate((element) => [...element.querySelectorAll('li, li *, h3, h4')].filter((each) => each.getBoundingClientRect().right > element.getBoundingClientRect().right).length);
  expect(over).toBe(0);
});
