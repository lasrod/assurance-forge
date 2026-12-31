// The Problems panel's filters (milestone 3, step 4, G2; PL8, PL9; PF1 to
// PF4 of docs/roadmap/problem-filters.md, #1329): a toggle for each severity
// with its count, all on at first; a row's menu hides every problem of its
// kind, its code; the line under the toggles says how many are shown, names
// the hidden kinds, each shown again on its own, and shows all. Kept for the
// user; the tab and the status bar count the whole list.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });
const rows = (page: Page) => list(page).getByRole('option');
const row = (page: Page, text: string | RegExp) => rows(page).filter({ hasText: text });
const filters = (page: Page, name = 'Problem filters') => page.getByRole('toolbar', { name });
const toggle = (page: Page, name: string, toolbar?: string) => filters(page, toolbar).getByRole('button', { name: new RegExp(`^${name} \\d+$`) });
const line = (page: Page) => page.getByTestId('problems-filtered');
const hiddenKinds = (page: Page, name = 'Hidden kinds') => line(page).getByRole('button', { name: new RegExp(`^${name} \\d+$`) });
const said = (page: Page) => page.getByTestId('problems-said');

async function opened(page: Page, sample = 'problems-registers.sacm.xmi', query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
}

test('each severity is a toggle with its count, all on at first; no source is offered (PF1)', async ({ page }) => {
  await opened(page);
  // Its texts have no language: information about the file (AF-LANG-001, #1307).
  await expect(filters(page).getByRole('button')).toHaveText([/^Errors\s*0$/, /^Warnings\s*2$/, /^Information\s*17$/]);
  for (const name of ['Errors', 'Warnings', 'Information']) {
    await expect(toggle(page, name)).toHaveAttribute('aria-pressed', 'true');
  }
  await expect(rows(page)).toHaveCount(19);
  await expect(line(page)).toHaveCount(0);
});

test('turning a severity off hides its problems; the tab and the status bar still count them all', async ({ page }) => {
  await opened(page);
  await toggle(page, 'Information').click();
  await expect(toggle(page, 'Information')).toHaveAttribute('aria-pressed', 'false');
  await expect(rows(page)).toHaveCount(2);
  await expect(line(page)).toContainText('Showing 2 of 19.');
  // A severity alone names no kind.
  await expect(hiddenKinds(page)).toHaveCount(0);
  // The tab counts errors and warnings alone, whatever the filters show.
  await expect(page.getByRole('tab', { name: 'Problems (2)', exact: true })).toBeVisible();
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 2 warnings');
  // Everything off: the panel says so.
  await toggle(page, 'Warnings').click();
  await expect(page.getByText('No problems match the filters.')).toBeVisible();
  // Both warnings are hidden, including the one with no mark on the diagram.
  await expect(page.getByTestId('problems-hidden')).toHaveText('2 errors and warnings hidden by filters');
  await line(page).getByRole('button', { name: 'Show all' }).click();
  await expect(rows(page)).toHaveCount(19);
  await expect(line(page)).toHaveCount(0);
});

test('a row’s context menu hides every problem of its kind, without choosing the row; the line names the kind (PF2, PF3)', async ({ page }) => {
  await opened(page);
  // The chosen row stays chosen, and the node selected stays selected: the menu acts on the row it opened on.
  await row(page, 'Solution Sn9 is evidence for nothing').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn9');
  await row(page, 'Goal G2 uses “ECU”').click({ button: 'right' });
  const menu = page.getByRole('menu', { name: /^More for this problem: Goal G2 uses “ECU”/ });
  await expect(menu).toBeVisible();
  // While it is open, the row it acts on is marked, and the chosen row is still the chosen one.
  await expect(row(page, 'Goal G2 uses “ECU”')).toHaveAttribute('data-context-target', '');
  await expect(list(page).getByRole('option', { selected: true })).toContainText('Sn9');
  const item = menu.getByRole('menuitem', { name: /Hide problems like this/ });
  // What it hides, and how many, as data on the item.
  await expect(item).toContainText('AF-GLOS-003 · 3 problems');
  await item.click();
  await expect(rows(page)).toHaveCount(16);
  await expect(row(page, 'which the glossary does not define')).toHaveCount(0);
  await expect(list(page).getByRole('option', { selected: true })).toContainText('Sn9');
  expect((await hook(page)).selected).toBe('Sn9');
  await expect(line(page)).toContainText('Showing 16 of 19.');
  await expect(hiddenKinds(page)).toHaveText(/^Hidden kinds\s*1$/);
  await expect(said(page)).toHaveText('“A word the glossary does not define” hidden (AF-GLOS-003). Showing 16 of 19.');
  // The counts are of the whole list.
  await expect(toggle(page, 'Information')).toHaveText(/17$/);
  // Kept for the user, and for the next file, where the kind has none: the line is not there.
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(rows(page)).toHaveCount(16);
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('problem-counts').click();
  await expect(rows(page)).toHaveCount(9);
  await expect(line(page)).toHaveCount(0);
});

test('the Hidden kinds menu lists each kind by its words and code, most problems first, and shows one again or all (PF3)', async ({ page }) => {
  await opened(page);
  for (const [text, code] of [
    ['The term “FMEA” has no definition', 'AF-GLOS-002'],
    ['Goal G2 uses “ECU”', 'AF-GLOS-003'],
    ['Solution Sn2 cites a whole artifact', 'check-evidence-citation-precision'],
  ] as const) {
    await row(page, text).click({ button: 'right' });
    await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
    await expect(rows(page).filter({ hasText: code })).toHaveCount(0);
  }
  await expect(rows(page)).toHaveCount(12);
  await expect(hiddenKinds(page)).toHaveText(/^Hidden kinds\s*3$/);
  await hiddenKinds(page).click();
  const menu = page.getByRole('menu', { name: 'Hidden kinds' });
  await expect(menu.getByRole('group', { name: 'Show again' })).toBeVisible();
  await expect(menu.getByRole('menuitem')).toHaveText([
    /^A word the glossary does not define\s*AF-GLOS-003 · 3 problems$/,
    /^A term with no definition\s*AF-GLOS-002 · 2 problems$/,
    /^Evidence reference too broad \(EV\.4 candidate\)\s*check-evidence-citation-precision · 2 problems$/,
    'Show all kinds',
  ]);
  // One shown again: its problems are back, the others still hidden, the focus on the button.
  await menu.getByRole('menuitem', { name: /^A term with no definition/ }).click();
  await expect(rows(page)).toHaveCount(14);
  await expect(hiddenKinds(page)).toHaveText(/^Hidden kinds\s*2$/);
  await expect(hiddenKinds(page)).toBeFocused();
  await expect(said(page)).toHaveText('“A term with no definition” shown again (AF-GLOS-002). Showing 14 of 19.');
  // Show all kinds brings back the kinds alone; Show all, the severities too (Q4).
  await toggle(page, 'Warnings').click();
  await hiddenKinds(page).click();
  await page.getByRole('menuitem', { name: 'Show all kinds' }).click();
  await expect(rows(page)).toHaveCount(17);
  await expect(toggle(page, 'Warnings')).toHaveAttribute('aria-pressed', 'false');
  await expect(hiddenKinds(page)).toHaveCount(0);
  // The button gone, the focus goes to Show all, which a severity still needs.
  await expect(line(page).getByRole('button', { name: 'Show all' })).toBeFocused();
  // Show all, from the keyboard: everything back, said, and the focus on the list, never the page.
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(19);
  await expect(said(page)).toHaveText('All problems shown. Showing 19 of 19.');
  await expect(list(page).getByRole('option').and(page.locator('[tabindex="0"]'))).toBeFocused();
});

test('from the keyboard: Shift+F10 opens the row’s menu, the focus goes on to the next row, and the kind comes back from the line (PF2)', async ({ page }) => {
  await opened(page);
  await row(page, 'Nothing in this file cites the resource “Old report”').click();
  await expect(row(page, 'The resource “Old report”')).toBeFocused();
  await page.keyboard.press('Shift+F10');
  const item = page.getByRole('menuitem', { name: /Hide problems like this/ });
  await expect(item).toBeFocused();
  await expect(item).toContainText('AF-REG-003 · 2 problems');
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(17);
  // The focus on the row that took the hidden row's place, not chosen: the node stays selected.
  await expect(row(page, 'The term “Hazard analysis” has no definition')).toBeFocused();
  await expect(list(page).getByRole('option', { selected: true })).toHaveCount(0);
  // The Menu key does the same.
  await page.keyboard.press('ContextMenu');
  await expect(page.getByRole('menuitem', { name: /Hide problems like this/ })).toBeFocused();
  await expect(page.getByRole('menuitem', { name: /Hide problems like this/ })).toContainText('AF-GLOS-002 · 2 problems');
  await page.keyboard.press('Escape');
  await expect(row(page, 'The term “Hazard analysis” has no definition')).toBeFocused();
  await expect(rows(page)).toHaveCount(17);
  // Back to the line: Shift+Tab from the list to Show all, then Hidden kinds.
  await page.keyboard.press('Shift+Tab');
  await expect(line(page).getByRole('button', { name: 'Show all' })).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(hiddenKinds(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menuitem', { name: /^A resource nothing in this file cites/ })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(19);
  // Nothing hidden: the line goes, and the focus with it goes to the list.
  await expect(line(page)).toHaveCount(0);
  await expect(list(page).getByRole('option').and(page.locator('[tabindex="0"]'))).toBeFocused();
});

test('the chosen row’s ⋯ holds the same menu, after the list in the Tab order (PF2)', async ({ page }) => {
  await opened(page);
  await row(page, 'Solution Sn2 has no location').click();
  await page.keyboard.press('Tab');
  const more = page.getByRole('button', { name: /^More for this problem: Solution Sn2 has no location/ });
  await expect(more).toBeFocused();
  // Shift+F10 on it opens the same menu; Escape gives the focus back to it.
  await page.keyboard.press('Shift+F10');
  await expect(page.getByRole('menuitem', { name: /Hide problems like this/ })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(more).toBeFocused();
  await page.keyboard.press('Enter');
  const item = page.getByRole('menuitem', { name: /Hide problems like this/ });
  await expect(item).toBeFocused();
  await expect(item).toContainText('AF-REG-002 · 2 problems');
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(17);
  await expect(row(page, 'has no location')).toHaveCount(0);
  // The ⋯ went with its row: the focus is on the row that took its place, not chosen, never on the page.
  await expect(row(page, 'Nothing in this file cites the resource “Old report”')).toBeFocused();
  await expect(list(page).getByRole('option', { selected: true })).toHaveCount(0);
});

test('the filters, and the line that names what they hide, stay in view while a long list scrolls', async ({ page }) => {
  await opened(page, 'safety-case-sanitized-strict.sacm.xmi');
  await row(page, 'SACM-MULT-001').first().click({ button: 'right' });
  await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
  await rows(page).last().scrollIntoViewIfNeeded();
  await expect(rows(page).last()).toBeInViewport();
  await expect(filters(page)).toBeInViewport();
  await expect(hiddenKinds(page)).toBeInViewport();
  // Its menu opens to the line's end, inside the panel, not over the next one.
  await hiddenKinds(page).click();
  const menu = (await page.getByRole('menu', { name: 'Hidden kinds' }).boundingBox())!;
  const panel = (await line(page).boundingBox())!;
  expect(menu.x + menu.width).toBeLessThanOrEqual(panel.x + panel.width + 1);
});

test('with Claims and evidence on, no source of its own is offered: its register raises no problem (PF7, #1329)', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Claims and evidence', exact: true }).click();
  await page.keyboard.press('Escape');
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await expect(filters(page).getByRole('button')).toHaveText([/^Errors\s*0$/, /^Warnings\s*2$/, /^Information\s*17$/]);
  await expect(rows(page)).toHaveCount(19);
});

test('in Japanese', async ({ page }) => {
  await opened(page, 'problems-registers.sacm.xmi', '&lang=ja');
  await expect(filters(page, '問題の絞り込み').getByRole('button')).toHaveText([/^エラー\s*0$/, /^警告\s*2$/, /^情報\s*17$/]);
  await list(page, '問題').getByRole('option').filter({ hasText: 'AF-GLOS-003' }).first().click({ button: 'right' });
  const item = page.getByRole('menuitem', { name: /この種類の問題を非表示/ });
  await expect(item).toContainText('AF-GLOS-003 · 3 件');
  await item.click();
  await expect(line(page)).toContainText('19 件中 16 件を表示しています。');
  await hiddenKinds(page, '非表示の種類').click();
  const menu = page.getByRole('menu', { name: '非表示の種類' });
  await expect(menu.getByRole('group', { name: '再表示' })).toBeVisible();
  await expect(menu.getByRole('menuitem')).toHaveText([/^用語集が定義していない語\s*AF-GLOS-003 · 3 件$/, 'すべての種類を表示']);
});

test('the status bar says how many errors and warnings the filters hide, kinds too, and opens the panel', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const hidden = page.getByTestId('problems-hidden');
  await expect(hidden).toHaveCount(0);
  // Information hidden: no marks hidden, nothing said.
  await toggle(page, 'Information').click();
  await expect(hidden).toHaveCount(0);
  await toggle(page, 'Errors').click();
  await expect(hidden).toHaveText('1 error or warning hidden by filters');
  // The warning's kind hidden.
  await row(page, 'AF-GSN-010').click({ button: 'right' });
  await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
  await expect(hidden).toHaveText('2 errors and warnings hidden by filters');
  // Coloured as the counts are: an error among them.
  await expect(hidden).toHaveAttribute('data-tone', 'error');
  // Kept to the next session: still said, and it opens the panel.
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await expect(hidden).toHaveText('2 errors and warnings hidden by filters');
  await hidden.click();
  await expect(filters(page)).toBeVisible();
  await line(page).getByRole('button', { name: 'Show all' }).click();
  await expect(hidden).toHaveCount(0);
});

test('hiding a glossary warning is reported even though it has no diagram mark (#1329)', async ({ page }) => {
  await opened(page);
  await row(page, 'AF-GLOS-001').click({ button: 'right' });
  await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
  await expect(line(page)).toContainText('Showing 18 of 19.');
  const hidden = page.getByTestId('problems-hidden');
  await expect(hidden).toHaveText('1 error or warning hidden by filters');
  await expect(hidden).toHaveAttribute('data-tone', 'warning');
  // Hiding the severity as well counts each warning only once.
  await toggle(page, 'Warnings').click();
  await expect(hidden).toHaveText('2 errors and warnings hidden by filters');
  await line(page).getByRole('button', { name: 'Show all' }).click();
  await expect(hidden).toHaveCount(0);
});

test('a severity’s icon has the colour of its words in forced colours, whichever theme (#1989)', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'forced colours are emulated in Chromium');
  for (const [scheme, theme] of [['dark', 'light'], ['light', 'dark']] as const) {
    await page.emulateMedia({ forcedColors: 'active', colorScheme: scheme });
    await opened(page, undefined, `&theme=${theme}`);
    const icons = filters(page).locator('svg');
    await expect(icons).toHaveCount(3);
    for (const [icon, words] of await icons.evaluateAll((all) => all.map((svg) => [getComputedStyle(svg).color, getComputedStyle(svg.closest('button')!).color])))
      expect(icon, `${scheme} system, ${theme} application`).toBe(words);
  }
});
