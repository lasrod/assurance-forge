// Support between modules (K4 of the contracts plan,
// docs/roadmap/modular-contracts.md, CA12): support that goes round through
// away elements, references or contracts is an error (AF-GSN-025), and so is
// a goal a contract cites at its top that is supported in its own module
// (AF-GSN-026), each under GSN3-MOD-014, with no repair, in either language.

import { expect, test, type Page } from '@playwright/test';

const CHECKS = 'cross-module-checks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const problems = (page: Page) => page.getByRole('listbox', { name: /^Problems$|^問題$/ }).getByRole('option');
const offered = (page: Page) => page.getByTestId('problem-repair');

async function opened(page: Page, query: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${CHECKS}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await page.getByTestId('problem-counts').getByRole('button').click();
}

test('a circle of support across modules and a supported goal a contract cites are errors in the Problems panel', async ({ page }) => {
  await opened(page, '&lang=en');
  const circle = problems(page).filter({ hasText: 'AF-GSN-025' });
  await expect(circle).toHaveCount(1);
  await expect(circle).toContainText(
    'Circular support across modules: Goal [Vehicle]G1, Strategy S1, Goal [Vehicle]G2, Goal [Braking]G1, Goal [Braking]G2 support each other through away elements, references or contracts.',
  );
  await expect(circle).toContainText('AF-GSN-025 · GSN3-MOD-014');
  // Not also a circle of lines in one package.
  await expect(problems(page).filter({ hasText: 'AF-GSN-001' })).toHaveCount(0);
  // Choosing it selects the first element it names, with no repair offered.
  await circle.click();
  await expect.poll(() => selected(page)).toBe('v_G1');
  await expect(offered(page)).toHaveCount(0);

  const supported = problems(page).filter({ hasText: 'AF-GSN-026' });
  await expect(supported).toHaveCount(1);
  await expect(supported).toContainText(
    'Goal G3 is supported in its own module, yet the contract module SteeringContract cites it as a goal requiring support.',
  );
  await expect(supported).toContainText('AF-GSN-026 · GSN3-MOD-014');
  await supported.click();
  await expect.poll(() => selected(page)).toBe('v_G3');
  await expect(offered(page)).toHaveCount(0);
});

test('both are said in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await expect(problems(page).filter({ hasText: 'AF-GSN-025' })).toContainText(
    'モジュールをまたぐ循環した支持：ゴール [Vehicle]G1、戦略 S1、ゴール [Vehicle]G2、ゴール [Braking]G1、ゴール [Braking]G2 が外部要素・参照・契約を通じて互いを支持しています。',
  );
  await expect(problems(page).filter({ hasText: 'AF-GSN-026' })).toContainText(
    'ゴール G3 は自身のモジュールで支持されていますが、契約モジュール SteeringContract が支持を要するゴールとして引用しています。',
  );
});
