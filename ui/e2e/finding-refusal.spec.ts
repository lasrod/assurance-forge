// A refusal of a finding about its problem is said at the Problem field
// (#991): under it, as its description, the field marked invalid and given
// the focus. The core counts a problem of white space alone as none written,
// such as a next-line character (U+0085), which the dialog's own check, a
// JavaScript trim, does not take away: that is the refusal a person can meet.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const dialog = (page: Page) => page.getByRole('dialog');
const problem = (page: Page) => page.getByTestId('finding-problem');

async function refused(page: Page, language: 'en' | 'ja', theme = 'light') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&theme=${theme}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-file').click();
  await dialog(page).getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await problem(page).fill('\u0085');
  await page.getByTestId('finding-file').click();
}

test('a problem not written is refused at the Problem field, its description and invalid', async ({ page }) => {
  await refused(page, 'en');
  await expect(problem(page)).toHaveAccessibleDescription('Error: Say what is wrong.');
  await expect(problem(page)).toHaveAttribute('aria-invalid', 'true');
  await expect(problem(page)).toBeFocused();
  // Said once, at the field: not again below the form.
  await expect(page.getByTestId('finding-refusal')).toHaveCount(0);
  await expect(dialog(page)).toBeVisible();
  // Written, the refusal goes, and the field is no longer invalid.
  await problem(page).fill('Vague.');
  await expect(problem(page)).not.toHaveAttribute('aria-invalid', 'true');
  await expect(problem(page)).toHaveAccessibleDescription('');
  await page.getByTestId('finding-file').click();
  await expect(dialog(page)).toHaveCount(0);
});

test('in Japanese too', async ({ page }) => {
  await refused(page, 'ja');
  await expect(problem(page)).toHaveAccessibleDescription('エラー: 問題点を書いてください。');
  await expect(problem(page)).toHaveAttribute('aria-invalid', 'true');
});

// Screenshots for the pull request, in test-results/a11y/, not committed.
test('screenshots of the refusal at the field', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'screenshots are taken in Chromium');
  for (const language of ['en', 'ja'] as const) {
    for (const theme of ['light', 'dark']) {
      await refused(page, language, theme);
      await expect(problem(page)).toHaveAttribute('aria-invalid', 'true');
      await dialog(page).screenshot({ path: `test-results/a11y/finding-refusal-${language}-${theme}.png` });
    }
  }
});
