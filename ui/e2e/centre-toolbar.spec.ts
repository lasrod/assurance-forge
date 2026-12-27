// The toolbar over the diagram in a narrow window (#1703, WCAG 1.4.10 and
// 2.5.8): the views to choose between, the zoom and the Legend wrap onto
// another row, and none is squeezed or cut.

import { expect, test, type Page } from '@playwright/test';

const WIDTH = 320;

async function opened(page: Page, sample: string, language: 'en' | 'ja') {
  await page.setViewportSize({ width: WIDTH, height: 800 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => page.evaluate(() => window.__assuranceForge?.viewport?.scale ?? null)).not.toBeNull();
}

/** Each control of the toolbar, and by how much a choice's words are cut: a
    button's may be a name for a screen reader alone. */
const controls = (page: Page) =>
  page.locator('.af-centre-header').evaluate((header) =>
    [...header.querySelectorAll<HTMLElement>('.datum-segmented label, button')].map((control) => {
      const box = control.getBoundingClientRect();
      const around = (control.closest('.datum-segmented') ?? control).getBoundingClientRect();
      const text = document.createRange();
      text.selectNodeContents(control);
      const words = text.getBoundingClientRect();
      return {
        name: control.textContent || control.getAttribute('aria-label'),
        height: Math.min(box.bottom, around.bottom) - Math.max(box.top, around.top),
        cut: control.localName === 'button' ? 0 : Math.max(around.left - words.left, words.right - around.right, 0),
        right: box.right,
      };
    }),
  );

async function whole(page: Page, atLeast: number) {
  // WebKit draws the layout of the window before for a moment after it
  // shrinks, so the toolbar is measured once it is in the window.
  await expect
    .poll(() => page.locator('.af-centre-header').evaluate((header) => header.getBoundingClientRect().right))
    .toBeLessThanOrEqual(WIDTH);
  const found = await controls(page);
  expect(found.length).toBeGreaterThanOrEqual(atLeast);
  for (const control of found) {
    expect.soft(control.cut, `${control.name}: cut`).toBeLessThanOrEqual(0.5);
    expect.soft(control.height, `${control.name}: height`).toBeGreaterThanOrEqual(24);
    expect.soft(control.right, `${control.name}: right`).toBeLessThanOrEqual(WIDTH);
  }
}

for (const language of ['en', 'ja'] as const) {
  test(`in a window ${WIDTH} px wide, each control over the diagram is whole (${language})`, async ({ page }) => {
    await opened(page, 'export-reading.sacm.xmi', language);
    // The two views, and at least the zoom, Fit and the Legend.
    await whole(page, 5);
  });
}

test(`in a window ${WIDTH} px wide, a contract module’s choice of form is whole too`, async ({ page }) => {
  await opened(page, 'contract-table.sacm.xmi', 'en');
  await page.setViewportSize({ width: 1400, height: 800 });
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^VehicleContract/ }).click();
  await expect(page.getByTestId('contract-form')).toBeVisible();
  await page.setViewportSize({ width: WIDTH, height: 800 });
  await whole(page, 7);
});
