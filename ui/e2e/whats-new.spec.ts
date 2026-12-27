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
      groups: [{ name: 'Fixed', entries: Array.from({ length: 40 }, (_, at) => [{ type: 'strong', parts: [text(`Lead ${at}`)] }, text(' goes on <b>as text</b> ('), { type: 'link', text: '#1577', href: 'https://github.com/lasrod/assurance-forge/issues/1577' }, text(', '), { type: 'link', text: 'the user guide', href: 'https://github.com/lasrod/assurance-forge/issues/1' }, text(').')]) }],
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

test('its text has the focus as it opens, so a key scrolls it before anything in it is pressed (#1848)', async ({ page }) => {
  // The long release alone, open from the start.
  await page.context().route('**/changelog.json', (route) => route.fulfill({ json: { releases: CHANGELOG.releases.slice(1) } }));
  await page.setViewportSize({ width: 1280, height: 500 });
  await page.goto('/?lang=en');
  await version(page).click();
  const last = dialog(page).getByText('Lead 39');
  await expect(last).toBeAttached();
  await expect(last).not.toBeInViewport();
  await expect(page.getByTestId('whats-new')).toBeFocused();
  await page.keyboard.press('End');
  await expect(last).toBeInViewport();
});

test('in Japanese its own words are Japanese and the changelog’s marked English; a narrow window cuts nothing', async ({ page }) => {
  await given(page);
  await page.setViewportSize({ width: 320, height: 640 });
  await page.goto('/?lang=ja');
  await version(page).click();
  await expect(release(page, '未リリース')).toHaveAttribute('aria-expanded', 'true');
  await expect(dialog(page).getByRole('heading', { level: 4, name: '追加 · 1' })).toBeVisible();
  await expect(dialog(page).getByText('A next thing.')).toHaveAttribute('lang', 'en');
  await release(page, '0.6.0 · 2026-12-23').click();
  await expect(dialog(page).getByText('the user guide').first()).toHaveAttribute('lang', 'en');
  const over = await dialog(page).evaluate((element) => [...element.querySelectorAll('li, li *, h3, h4')].filter((each) => each.getBoundingClientRect().right > element.getBoundingClientRect().right).length);
  expect(over).toBe(0);
});

test('Tab through its links never leaves the focus out of sight, at 400 % zoom', async ({ page, browserName }) => {
  await page.setViewportSize({ width: 320, height: 256 });
  await page.goto('/?lang=ja');
  await version(page).click();
  // The build's own, from its top: a list made for the test did not show it.
  await expect(dialog(page).getByRole('link').first()).toBeVisible();
  // From the newest release on: what is not released yet may hold a single
  // entry, and too few links to go through.
  const newest = dialog(page).getByRole('button', { name: /^\d+\.\d+\.\d+/ }).first();
  if ((await newest.getAttribute('aria-expanded')) !== 'true') await newest.click();
  await expect(newest).toHaveAttribute('aria-expanded', 'true');
  await newest.focus();
  // Safari's own Tab passes links by; with Alt it takes them.
  const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  let links = 0;
  for (let at = 0; at < 24; at += 1) {
    await page.keyboard.press(tab);
    const seen = await dialog(page).evaluate((element) => {
      const focused = document.activeElement!;
      // The dialog's visible part: what holds the role can be longer.
      const [its, view] = [focused.getBoundingClientRect(), element.closest('.datum-dialog')!.getBoundingClientRect()];
      return { link: focused.tagName === 'A', in: its.bottom > view.top && its.top < view.bottom && view.height <= window.innerHeight };
    });
    expect(seen.in, `stop ${at}`).toBe(true);
    links += seen.link ? 1 : 0;
  }
  expect(links).toBeGreaterThan(5);
});
