// The GSN checks of away elements and the registers (M5 of the modular plan,
// docs/roadmap/modular-extension.md): a line from an away goal is an error
// under the away goal's requirement, repaired by removing the line; an away
// element's own text that differs from what it cites is a warning under its
// kind's requirement, repaired by clearing that text (W95, #742); and the
// Claims and evidence tab pairs
// the evidence an away solution cites with the claim of its module, on the
// away solution's line, marked as away (MX20).

import { expect, test, type Page } from '@playwright/test';
import { listLines, toggletipSaid } from './patterns';

const CHECKS = 'modular-checks.sacm.xmi';
const MODULAR = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const problems = (page: Page, name = 'Problems') => page.getByRole('listbox', { name }).getByRole('option');
const offered = (page: Page) => page.getByTestId('problem-repair');

async function opened(page: Page, sample: string, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function problemsPanel(page: Page) {
  await page.getByTestId('problem-counts').click();
}

test('a line from an away goal is an error under GSN3-MOD-003, repaired by removing the line', async ({ page }) => {
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  const developed = problems(page).filter({ hasText: 'AF-GSN-014' });
  await expect(developed).toHaveCount(2);
  await expect(developed.first()).toContainText(
    'Goal BG1 is an away element with a line from it to Goal G2, but an away element is not developed where it is repeated.',
  );
  await expect(developed.first()).toContainText('AF-GSN-014 · GSN3-MOD-003');
  await expect(developed.nth(1)).toContainText('to Context C1');
  await developed.first().click();
  await expect(offered(page)).toHaveCount(1);
  await expect(offered(page).getByRole('button')).toHaveText('Remove the line from BG1 to G2');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(problems(page).filter({ hasText: 'AF-GSN-014' })).toHaveCount(1);
  // One undo step.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(problems(page).filter({ hasText: 'AF-GSN-014' })).toHaveCount(2);
  await expect(status(page)).not.toHaveText(/AF-/);
});

test('an away solution whose own text differs is a warning under GSN3-MOD-004, repaired by clearing that text, in either language', async ({ page }) => {
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  const stale = problems(page).filter({ hasText: 'AF-GSN-015' });
  await expect(stale).toHaveCount(1);
  await expect(stale).toContainText(
    'Solution BSn1 is an away element whose own text in the file does not match the element it cites (ID, description). The diagram draws what it cites.',
  );
  await expect(stale).toContainText('AF-GSN-015 · GSN3-MOD-004');
  // The away context repeats its context exactly: no problem.
  await expect(problems(page).filter({ hasText: /AF-GSN-01[45]/ }).filter({ hasText: 'Context BC1' })).toHaveCount(0);
  await stale.click();
  await expect.poll(() => selected(page)).toBe('away_solution');
  // W95 (#742): its own text cleared, one undo step; the diagram draws what it drew.
  await expect(offered(page)).toHaveCount(1);
  await expect(offered(page).getByRole('button')).toHaveText('Clear the own text of BSn1 in the file, keeping what it cites');
  const drawn = (await hook(page)).drawn;
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(problems(page).filter({ hasText: 'AF-GSN-015' })).toHaveCount(0);
  await expect(status(page)).toHaveText('Own text of BSn1 in the file cleared: it repeats what it cites.');
  expect((await hook(page)).drawn).toEqual(drawn);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(problems(page).filter({ hasText: 'AF-GSN-015' })).toHaveCount(1);

  await opened(page, CHECKS, '&lang=ja');
  await problemsPanel(page);
  const japanese = problems(page, '問題').filter({ hasText: 'AF-GSN-015' });
  await expect(japanese).toContainText('ソリューション BSn1 は外部要素ですが、ファイル内の自身の文が引用先の要素と一致しません（ID、説明）。');
  await japanese.click();
  await expect(offered(page).getByRole('button')).toHaveText('BSn1 のファイル内の自身の文を削除し、引用先の文を残す');
  await expect(problems(page, '問題').filter({ hasText: 'AF-GSN-014' }).first()).toContainText('ゴール BG1 は外部要素ですが、ゴール G2 への線が出ています。');
});

test('the standard’s clause is behind a (?) above the list, for the chosen problem, in either language', async ({ page }) => {
  // U8 of docs/roadmap/ui-text.md: the words say what is wrong and where; the
  // clause, and the rule they leave out, are behind the (?). It is beside the
  // list, as an option of a list box holds no control (#1398).
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  const tip = page.getByTestId('problem-tip');
  const developed = problems(page).filter({ hasText: 'AF-GSN-014' }).first();
  await expect(developed).not.toContainText('GSN 1:4.3.2');
  await expect(problems(page).getByRole('button', { name: /^About/ })).toHaveCount(0);
  await expect(tip).toHaveCount(0);
  // From the keyboard: the row chosen, and the (?) is the stop before the list or its other commands.
  await developed.focus();
  await page.keyboard.press('Enter');
  await expect(developed).toHaveAttribute('aria-selected', 'true');
  const button = tip.getByRole('button', { name: 'About AF-GSN-014' });
  await button.focus();
  await page.keyboard.press('Enter');
  await expect(await toggletipSaid(tip)).toHaveText('GSN 1:4.3.2: an away element is developed in the module that holds what it cites.');
  await expect(developed).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Escape');
  // A problem with nothing left out of its words has none.
  await problems(page).filter({ hasText: 'AF-REG-002' }).first().click();
  await expect(tip).toHaveCount(0);

  await opened(page, CHECKS, '&lang=ja');
  await problemsPanel(page);
  await problems(page, '問題').filter({ hasText: 'AF-GSN-015' }).click();
  await tip.getByRole('button', { name: 'AF-GSN-015 について' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('GSN 表 1:4-1：外部要素は引用先の要素をそのまま繰り返します。');
});

test('in a window 320 px wide, the (?) with a problem’s clause is inside it (WCAG 1.4.10, #1398)', async ({ page }) => {
  await opened(page, CHECKS, '&lang=en');
  await page.setViewportSize({ width: 320, height: 640 });
  await problemsPanel(page);
  await problems(page).filter({ hasText: 'AF-GSN-015' }).click();
  const tip = (await page.getByTestId('problem-tip').getByRole('button').boundingBox())!;
  expect(tip.x).toBeGreaterThanOrEqual(0);
  expect(tip.x + tip.width).toBeLessThanOrEqual(320);
});

test('a row the arrow keys move to is not behind the filters and the chosen problem’s repair (WCAG 2.4.11, #1398)', async ({ page }) => {
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  await problems(page).filter({ hasText: 'AF-GSN-015' }).click();
  const rows = await problems(page).count();
  const hidden = () =>
    page.evaluate(() => document.querySelector('.af-problem-head')!.getBoundingClientRect().bottom - document.activeElement!.getBoundingClientRect().top);
  for (const key of ['End', ...Array<string>(rows - 1).fill('ArrowUp')]) {
    await page.keyboard.press(key);
    await expect.poll(hidden).toBeLessThanOrEqual(1);
  }
  await expect(problems(page).first()).toBeFocused();
});

/** View ▸ Claims and evidence, from the menu as the user does it. */
async function claimsAndEvidence(page: Page, view = 'View', name = 'Claims and evidence') {
  await page.getByRole('menuitem', { name: view, exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name, exact: true }).click();
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('cse-panel')).toBeVisible();
}

const cseRow = (page: Page, id: string, name = 'Claims and evidence') => page.getByRole('grid', { name }).locator(`tbody tr[data-id="${id}"]`);
const cseIds = (page: Page, name = 'Claims and evidence') =>
  page
    .getByRole('grid', { name })
    .locator('tbody tr[data-id]')
    .evaluateAll((each) => each.map((element) => element.getAttribute('data-id')));

test('the Claims and evidence tab lists the cited evidence in the local claim\'s row, once per away solution, marked as away', async ({ page }) => {
  await opened(page, MODULAR, '&lang=en');
  await claimsAndEvidence(page);
  await expect.poll(() => cseIds(page)).toEqual(['G1', 'BG1']);
  // The evidence is the cited test report; the claim is the vehicle module's.
  await expect.poll(() => listLines(cseRow(page, 'BG1').getByTestId('cse-piece'))).toEqual(['BSn1 BrakeTestReport']);
  await expect.poll(() => listLines(cseRow(page, 'G1').getByTestId('cse-piece'))).toEqual(['BSn1 BrakeTestReport away, from Braking', 'BSn1 BrakeTestReport away, from BrakingInterface']);
  // Its button selects the away solution's line, in the vehicle module.
  await cseRow(page, 'G1').getByRole('button', { name: 'BSn1' }).nth(1).click();
  await expect.poll(() => selected(page)).toBe('ev_vehicle G1 away_solution_interface');
  // The piece cited twice in the row: only the line chosen is current, not both of BSn1's (#1444).
  await expect(cseRow(page, 'G1').locator('[aria-current="true"]')).toHaveCount(1);

  // Kept on for the user: its tab, in Japanese.
  await opened(page, MODULAR, '&lang=ja');
  await page.getByRole('tab', { name: '主張と証拠' }).click();
  await expect(page.getByTestId('cse-panel')).toBeVisible();
  await expect.poll(async () => (await listLines(cseRow(page, 'G1', '主張と証拠').getByTestId('cse-piece')))[0]).toBe('BSn1 BrakeTestReport 外部（Braking から）');
});

test('the Evidence tab lists what the cited evidence supports through away solutions, marked as away, in either language', async ({ page }) => {
  // V32: as the Claims and evidence tab pairs it, and AF-REG-001 counts it.
  await opened(page, MODULAR, '&lang=en');
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  await expect(page.getByTestId('evidence-panel')).toBeVisible();
  const row = page.getByRole('grid', { name: 'Evidence' }).locator('tbody tr[data-id="BSn1"]');
  await expect(row).toContainText('BG1, G1 (away, in Vehicle)');
  await expect(page.getByRole('grid', { name: 'Evidence' }).locator('tbody tr[data-id]')).toHaveCount(1);

  await opened(page, MODULAR, '&lang=ja');
  // Kept open for the user: its tab.
  await page.getByRole('tab', { name: '証拠' }).click();
  await expect(page.getByRole('grid', { name: '証拠' }).locator('tbody tr[data-id="BSn1"]')).toContainText('BG1、G1（外部、Vehicle 内）');
});
