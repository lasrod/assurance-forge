// Which build is running, at the end of the menu bar whatever is open
// (#1266), so that a screenshot says which build it is of. The build under
// test is neither a release nor the daily build.

import { expect, test, type Page } from '@playwright/test';

const label = (page: Page) => page.getByRole('banner').getByTestId('build');
const revision = (page: Page) => page.evaluate(() => window.__assuranceForge?.revision);

async function opened(page: Page, query = '&lang=en') {
  await page.goto(`/?sample=sacm_example_core_argument.sacm.xmi${query}`);
  await expect.poll(() => revision(page)).toBe(1);
}

test('the build is in the window\'s corner on the welcome page and with a case open', async ({ page }) => {
  const build = /^Development build · \d+\.\d+\.\d+\S* · [0-9a-f]{7}$/;
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/?lang=en');
  await expect(label(page)).toHaveText(build);
  await opened(page);
  await expect(label(page)).toHaveText(build);
  await expect(label(page)).toBeInViewport({ ratio: 1 });
  const box = (await label(page).boundingBox())!;
  const menus = (await page.getByRole('menubar').boundingBox())!;
  // At the end of the menus' own line: it makes the bar no taller.
  // Its words end 12px from the window's edge, the button's own 4px among them (#1577).
  expect(box.x + box.width).toBeCloseTo(1272, 0);
  expect(box.y).toBeGreaterThanOrEqual(menus.y);
  expect(box.y + box.height).toBeLessThanOrEqual(menus.y + menus.height);
});

test('in Japanese it says so in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await expect(label(page)).toHaveText(/^開発ビルド · \d+\.\d+\.\d+\S* · [0-9a-f]{7}$/);
});

test('in a window too narrow for both, the build goes under the menus, whole', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await opened(page);
  const box = (await label(page).boundingBox())!;
  const menus = (await page.getByRole('menubar').boundingBox())!;
  expect(box.y).toBeGreaterThanOrEqual(menus.y + menus.height - 0.5);
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(320.5);
  // The menus keep a line of their own.
  const tops = await page.getByRole('menubar').getByRole('menuitem').evaluateAll((items) => items.map((item) => item.getBoundingClientRect().top));
  expect(new Set(tops).size).toBe(1);
});

test('with text too large for one line, the build breaks between its parts and is not cut off', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 640 });
  await opened(page);
  await page.addStyleTag({ content: '[data-testid="build"] { font-size: 24px !important; line-height: 1.5 !important; }' });
  const { right, left, clipped, lines, broken } = await label(page).evaluate((element) => {
    const box = element.getBoundingClientRect();
    const range = document.createRange();
    range.selectNodeContents(element);
    return { left: box.left, right: box.right, clipped: element.scrollWidth > element.clientWidth, lines: new Set([...range.getClientRects()].map((rect) => Math.round(rect.top))).size, broken: [...element.querySelectorAll('.af-build-part')].filter((part) => part.getBoundingClientRect().height > 1.5 * 24 + 1).length };
  });
  expect(lines).toBeGreaterThan(1);
  expect(left).toBeGreaterThanOrEqual(0);
  expect(right).toBeLessThanOrEqual(320.5);
  expect(clipped).toBe(false);
  expect(broken).toBe(0);
});
