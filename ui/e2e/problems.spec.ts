// The problem list (milestone 1, step 2): the Problems panel lists what is
// wrong with the case, the status bar counts it, and choosing a problem
// shows its element. The list follows each edit.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const counts = (page: Page) => page.getByTestId('problem-counts');
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });

async function opened(page: Page, sample = SAMPLE, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBeGreaterThanOrEqual(1);
}

test('the status bar counts the problems and opens the panel, which lists them errors first', async ({ page }) => {
  await opened(page);
  // The sample gives an Assumption as an inference's premise (an error) and
  // supports a Goal marked undeveloped (a warning); and, as information, its
  // two pieces of evidence have no location (AF-REG-002), and cite nothing,
  // so each is an EV.4 and an EV.7 candidate (SCCG 0.12.0, #1397), and its
  // texts have no language (AF-LANG-001, #1307).
  await expect(counts(page)).toHaveText('1 error, 1 warning');
  await expect(list(page)).toBeHidden();
  await counts(page).click();
  await expect(list(page)).toBeVisible();
  // The tab counts the error and the warning, as the status bar does; the list holds all nine.
  await expect(page.getByRole('tab', { name: 'Problems (2)', exact: true })).toHaveAttribute('aria-selected', 'true');
  const rows = list(page).getByRole('option');
  await expect(rows).toHaveCount(9);
  await expect(rows.nth(0)).toContainText('is supported by Assumption cl_assumption_1');
  await expect(rows.nth(0)).toContainText('AF-GSN-004 · GSN3-CORE-015');
  await expect(rows.nth(0).getByRole('img', { name: 'Error' })).toBeVisible();
  await expect(rows.nth(1)).toContainText('Goal cl_sub_2 is marked undeveloped but is supported');
  await expect(rows.nth(1).getByRole('img', { name: 'Warning' })).toBeVisible();
  // Information about the file before the evidence's (P6).
  await expect(rows.nth(2)).toContainText('The case has texts with no language');
  await expect(rows.nth(3)).toContainText('has no location');
  await expect(rows.nth(3).getByRole('img', { name: 'Information' })).toBeVisible();
});

test('choosing a problem selects its element, and the keyboard moves through the list', async ({ page }) => {
  await opened(page);
  await counts(page).click();
  const rows = list(page).getByRole('option');
  await rows.nth(1).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_2');
  await page.keyboard.press('ArrowUp');
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
});

test('the list follows an edit and its undo', async ({ page }) => {
  await opened(page);
  await counts(page).click();
  // The dock opened takes height from the canvas: the whole diagram shown again.
  await page.getByRole('button', { name: 'Fit to view' }).click();
  // A Strategy added alone supports nothing yet: a third problem.
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_top')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(
    box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await page.getByRole('menu').getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect(counts(page)).toHaveText('1 error, 2 warnings');
  await expect(list(page).getByRole('option')).toHaveCount(10);
  await expect(list(page).getByRole('option').nth(2)).toContainText('supports nothing: a Strategy or choice needs a Goal under it.');
  await expect(list(page).getByRole('option').nth(2)).toContainText('AF-GSN-008');

  await page.keyboard.press('Control+z');
  await expect(counts(page)).toHaveText('1 error, 1 warning');
  await expect(list(page).getByRole('option')).toHaveCount(9);
});

test('a case with no problems says so', async ({ page }) => {
  await opened(page, 'no-problems.sacm.xmi');
  await expect(counts(page)).toHaveText('0 errors, 0 warnings');
  await counts(page).click();
  await expect(page.getByText('No problems found.')).toBeVisible();
});

test('the problems are in Japanese', async ({ page }) => {
  await opened(page, SAMPLE, '&lang=ja');
  await expect(counts(page)).toHaveText('エラー 1 件、警告 1 件');
  await counts(page).click();
  const rows = list(page, '問題').getByRole('option');
  await expect(rows.nth(0)).toContainText('前提 cl_assumption_1 に支持されています');
  await expect(rows.nth(1).getByRole('img', { name: '警告' })).toBeVisible();
});

test('in a narrow window a problem’s code goes under its words, which take the row’s width; in a wide one it stays beside them (#1561)', async ({ page }) => {
  await opened(page, 'modular-checks.sacm.xmi', '&lang=en');
  await counts(page).click();
  const row = list(page).getByRole('option').first();
  /** Where the words' and the code's text is, and the row's room. */
  const placed = () =>
    row.evaluate((element) => {
      const text = (part: string) => {
        const range = document.createRange();
        range.selectNodeContents(element.querySelector(part)!);
        const box = range.getBoundingClientRect();
        return { left: box.left, top: box.top, bottom: box.bottom, width: box.width };
      };
      return { words: text('.datum-list-item-label'), code: text('.datum-list-item-meta'), row: element.clientWidth, over: element.scrollWidth - element.clientWidth };
    });
  const wide = await placed();
  expect(wide.code.top).toBeLessThan(wide.words.bottom);
  expect(wide.code.left).toBeGreaterThan(wide.words.left + wide.words.width - 1);
  await page.setViewportSize({ width: 320, height: 700 });
  // The narrow window's panels are drawn anew, with the canvas first.
  await counts(page).click();
  await expect(row).toBeVisible();
  await expect.poll(async () => (await placed()).row).toBeLessThan(320);
  const narrow = await placed();
  expect(narrow.code.top).toBeGreaterThanOrEqual(narrow.words.bottom - 1);
  expect(Math.abs(narrow.code.left - narrow.words.left)).toBeLessThan(1);
  expect(narrow.words.width).toBeGreaterThan(narrow.row / 2);
  expect(narrow.over).toBe(0);
});
