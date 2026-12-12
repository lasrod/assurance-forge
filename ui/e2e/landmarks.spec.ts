// The window's landmarks: every part of the page is in one, so a
// screen-reader user who moves by landmark misses nothing (#1068). Checked
// by axe-core's rules about landmarks, on the welcome page and with a case
// open, and the menu bar named as the window's banner.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const AXE = require.resolve('axe-core/axe.min.js');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge);

/** axe-core's violations of its landmark rules (`region` and those tagged for landmarks) on the page as it is. */
async function landmarkViolations(page: Page) {
  await page.addScriptTag({ path: AXE });
  return page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: Document, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const rules = ['region', 'landmark-banner-is-top-level', 'landmark-main-is-top-level', 'landmark-no-duplicate-banner', 'landmark-no-duplicate-main', 'landmark-one-main', 'landmark-unique'];
    const result = await axe.run(document, { runOnly: { type: 'rule', values: rules } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
}

test('on the welcome page the menu bar is in the banner and nothing is outside a landmark (#1068)', async ({ page }) => {
  await page.goto('/?lang=en');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByRole('banner').getByRole('menubar')).toBeVisible();
  await expect(page.getByRole('main')).toHaveCount(1);
  expect(await landmarkViolations(page)).toEqual([]);
});

test('with a case open the menu bar is in the banner and nothing is outside a landmark (#1068)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(page.getByRole('banner').getByRole('menubar')).toBeVisible();
  expect(await landmarkViolations(page)).toEqual([]);
});
