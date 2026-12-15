// The Problems panel's filters (milestone 3, step 4, G2; PL8, PL9): a toggle
// for each severity and each source with its count, all on at first, kept
// for the user; the tab and the status bar count the whole list, and the
// panel says how many it shows.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });
const rows = (page: Page) => list(page).getByRole('option');
const filters = (page: Page, name = 'Problem filters') => page.getByRole('toolbar', { name });
const toggle = (page: Page, name: string, toolbar?: string) => filters(page, toolbar).getByRole('button', { name: new RegExp(`^${name} \\d+$`) });

async function opened(page: Page, sample = 'problems-registers.sacm.xmi', query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
}

test('each severity and source is a toggle with its count, all on at first', async ({ page }) => {
  await opened(page);
  // Its texts have no language: information about the file (AF-LANG-001, #1307).
  await expect(filters(page).getByRole('button')).toHaveText([/^Errors\s*0$/, /^Warnings\s*2$/, /^Information\s*15$/, /^File\s*1$/, /^Evidence\s*5$/, /^Glossary\s*6$/, /^Guidelines\s*5$/]);
  for (const name of ['Errors', 'Warnings', 'Information', 'File', 'Evidence', 'Glossary']) {
    await expect(toggle(page, name)).toHaveAttribute('aria-pressed', 'true');
  }
  await expect(rows(page)).toHaveCount(17);
  await expect(page.getByTestId('problems-filtered')).toHaveCount(0);
  // Claims and evidence is offered only while its tab is on (CS11).
  await expect(toggle(page, 'Claims and evidence')).toHaveCount(0);
});

test('turning a severity or a source off hides its problems; the tab and the status bar still count them all', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Information').click();
  await expect(toggle(page, 'Information')).toHaveAttribute('aria-pressed', 'false');
  await expect(rows(page)).toHaveCount(2);
  await expect(page.getByTestId('problems-filtered')).toContainText('Showing 2 of 17.');
  await expect(page.getByRole('tab', { name: 'Problems (17)' })).toBeVisible();
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 2 warnings');
  // Two filters combine: of the warnings, the glossary's goes too.
  await toggle(page, 'Glossary').click();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toContainText('AF-REG-001');
  // Everything off: the panel says so.
  await toggle(page, 'Warnings').click();
  await expect(page.getByText('No problems match the filters.')).toBeVisible();
  // Show all turns every filter on again.
  await page.getByTestId('problems-filtered').getByRole('button', { name: 'Show all' }).click();
  await expect(rows(page)).toHaveCount(17);
  await expect(page.getByTestId('problems-filtered')).toHaveCount(0);
});

test('the filters are kept for the user, from one file to the next', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Information').click();
  await expect(rows(page)).toHaveCount(2);
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(toggle(page, 'Information')).toHaveAttribute('aria-pressed', 'false');
  await expect(rows(page)).toHaveCount(2);
  // Another file: the same filters. The core sample shows its error and warning.
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(rows(page)).toHaveCount(2);
  await expect(page.getByTestId('problems-filtered')).toContainText('Showing 2 of 5.');
});

test('a source turned off stays offered while it has no problems, and turned on keeps its toggle and the focus', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Glossary').click();
  // A case with no glossary: no glossary problems, the toggle still there.
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(toggle(page, 'Glossary')).toHaveAttribute('aria-pressed', 'false');
  // From the keyboard: the toggle stays, on, with the focus.
  await toggle(page, 'Glossary').focus();
  await page.keyboard.press('Space');
  await expect(toggle(page, 'Glossary')).toHaveAttribute('aria-pressed', 'true');
  await expect(toggle(page, 'Glossary')).toBeFocused();
});

test('the filters stay in view while a long list scrolls', async ({ page }) => {
  await opened(page, 'safety-case-sanitized-strict.sacm.xmi');
  await rows(page).last().scrollIntoViewIfNeeded();
  await expect(rows(page).last()).toBeInViewport();
  await expect(filters(page)).toBeInViewport();
});

test('with Claims and evidence on, its source is offered and filters its problems', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Claims and evidence', exact: true }).click();
  await page.keyboard.press('Escape');
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await expect(toggle(page, 'Claims and evidence')).toHaveText(/2$/);
  await expect(rows(page)).toHaveCount(19);
  await toggle(page, 'Claims and evidence').click();
  await expect(rows(page)).toHaveCount(17);
});

test('in Japanese', async ({ page }) => {
  await opened(page, 'problems-registers.sacm.xmi', '&lang=ja');
  await expect(filters(page, '問題の絞り込み').getByRole('button')).toHaveText([/^エラー\s*0$/, /^警告\s*2$/, /^情報\s*15$/, /^ファイル\s*1$/, /^証拠\s*5$/, /^用語集\s*6$/, /^ガイドライン\s*5$/]);
  await toggle(page, '情報', '問題の絞り込み').click();
  await expect(page.getByTestId('problems-filtered')).toContainText('17 件中 2 件を表示しています。');
});

test('the status bar says how many errors and warnings the filters hide, and opens the panel', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const hidden = page.getByTestId('problems-hidden');
  await expect(hidden).toHaveCount(0);
  // Information hidden: no marks hidden, nothing said.
  await toggle(page, 'Information').click();
  await expect(hidden).toHaveCount(0);
  await toggle(page, 'Errors').click();
  await expect(hidden).toHaveText('1 error or warning hidden by filters');
  await toggle(page, 'Warnings').click();
  await expect(hidden).toHaveText('2 errors and warnings hidden by filters');
  // Coloured as the counts are: an error among them.
  await expect(hidden).toHaveAttribute('data-tone', 'error');
  // Kept to the next session: still said, and it opens the panel.
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await expect(hidden).toHaveText('2 errors and warnings hidden by filters');
  await hidden.click();
  await expect(filters(page)).toBeVisible();
  await page.getByTestId('problems-filtered').getByRole('button', { name: 'Show all' }).click();
  await expect(hidden).toHaveCount(0);
});
