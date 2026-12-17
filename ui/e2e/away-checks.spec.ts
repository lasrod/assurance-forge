// The GSN checks of away elements and the registers (M5 of the modular plan,
// docs/roadmap/modular-extension.md): a line from an away goal is an error
// under the away goal's requirement, repaired by removing the line; an away
// element's own text that differs from what it cites is a warning under its
// kind's requirement, repaired by clearing that text (W95, #742); and the
// Claims and evidence tab pairs
// the evidence an away solution cites with the claim of its module, on the
// away solution's line, marked as away (MX20).

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';

const CHECKS = 'modular-checks.sacm.xmi';
const MODULAR = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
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
  await canvas(page).focus();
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
  await canvas(page).focus();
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

test('the standard’s clause is a toggletip on the problem row, which Tab reaches on the chosen row, in either language', async ({ page }) => {
  // U8 of docs/roadmap/ui-text.md: the words say what is wrong and where;
  // the clause, and the rule they leave out, are behind the row's (?).
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  const developed = problems(page).filter({ hasText: 'AF-GSN-014' }).first();
  await expect(developed).not.toContainText('GSN 1:4.3.2');
  const tip = developed.getByTestId('problem-tip');
  const button = tip.getByRole('button', { name: 'About AF-GSN-014' });
  await expect(button).toBeVisible();
  // A row with nothing left out of its words has none.
  await expect(problems(page).filter({ hasText: 'AF-REG-002' }).getByTestId('problem-tip')).toHaveCount(0);
  // Pressing it opens it, and leaves the row as it is: nothing is chosen.
  await button.click();
  const said = await toggletipSaid(tip);
  await expect(said).toHaveText('GSN 1:4.3.2: an away element is developed in the module that holds what it cites.');
  await expect(developed).toHaveAttribute('aria-selected', 'false');
  expect(await selected(page)).toBeNull();
  await page.keyboard.press('Escape');
  await expect(said).toHaveText('');
  // Tab reaches only the tip of the row that is the list's stop: the first
  // while none is chosen, then the chosen one. The list stays one stop and one more.
  const other = problems(page).filter({ hasText: 'AF-GSN-014' }).nth(1);
  const otherButton = other.getByTestId('problem-tip').getByRole('button');
  await expect(button).toHaveAttribute('tabindex', '0');
  await expect(otherButton).toHaveAttribute('tabindex', '-1');
  await other.click();
  await expect(other).toHaveAttribute('aria-selected', 'true');
  await expect(otherButton).toHaveAttribute('tabindex', '0');
  await expect(button).toHaveAttribute('tabindex', '-1');
  // From the chosen row, Tab reaches its (?), Enter opens it, and the row stays chosen.
  await other.focus();
  await page.keyboard.press('Tab');
  await expect(otherButton).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(await toggletipSaid(other.getByTestId('problem-tip'))).toHaveText(/^GSN 1:4\.3\.2: /);
  await expect(other).toHaveAttribute('aria-selected', 'true');

  await opened(page, CHECKS, '&lang=ja');
  await problemsPanel(page);
  const japanese = problems(page, '問題').filter({ hasText: 'AF-GSN-015' });
  const jaTip = japanese.getByTestId('problem-tip');
  await jaTip.getByRole('button', { name: 'AF-GSN-015 について' }).click();
  await expect(await toggletipSaid(jaTip)).toHaveText('GSN 表 1:4-1：外部要素は引用先の要素をそのまま繰り返します。');
});

// DATUM 0.4.0-rc.10's list takes Enter, Space and a typed name (lasrod/datum-ui#129, #148): not from the
// (?) inside a row, which opens with Enter or Space and leaves the row, and the list, as they are. DATUM
// leaves a control's keys to it since 0.4.0-rc.12 (lasrod/datum-ui#177).
test('the (?) on a problem row opens by Enter and Space, chooses no row, and a letter typed there goes nowhere', async ({ page }) => {
  await opened(page, CHECKS, '&lang=en');
  await problemsPanel(page);
  const first = problems(page).first();
  const tip = first.getByTestId('problem-tip');
  const button = tip.getByRole('button');
  await expect(first).toHaveAttribute('aria-selected', 'false');
  for (const key of ['Space', 'Enter']) {
    await button.focus();
    await page.keyboard.press(key);
    await expect(button).toHaveAttribute('aria-expanded', 'true');
    await expect(first).toHaveAttribute('aria-selected', 'false');
    expect(await selected(page)).toBeNull();
    await page.keyboard.press('Escape');
    await expect(button).toHaveAttribute('aria-expanded', 'false');
  }
  await button.focus();
  await page.keyboard.press('s');
  await expect(button).toBeFocused();
  await expect(problems(page).and(page.locator('[aria-selected="true"]'))).toHaveCount(0);
  expect(await selected(page)).toBeNull();
  // Nor do the list's own keys, from the (?) or its open tip: no other problem is chosen, and the focus stays.
  await page.keyboard.press('Enter');
  await expect(button).toHaveAttribute('aria-expanded', 'true');
  for (const key of ['ArrowDown', 'ArrowUp', 'End', 'Home', 'PageDown', 'PageUp']) {
    await page.keyboard.press(key);
    await expect(button).toBeFocused();
    await expect(problems(page).and(page.locator('[aria-selected="true"]'))).toHaveCount(0);
    expect(await selected(page)).toBeNull();
  }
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

test('the Claims and evidence tab pairs the cited evidence with the local claim through each away solution, marked as away', async ({ page }) => {
  await opened(page, MODULAR, '&lang=en');
  await claimsAndEvidence(page);
  const own = 'ev_braking BG1 BSn1 BG1';
  const away = 'ev_vehicle G1 away_solution G1';
  const through = 'ev_vehicle G1 away_solution_interface G1';
  await expect.poll(() => cseIds(page)).toEqual([own, away, through]);
  // The evidence is the cited test report; the claim is the vehicle module's.
  await expect(cseRow(page, own).locator('td, th')).toHaveText(['BG1 BrakingSafe', 'BSn1 BrakeTestReport', 'Supports', 'None', 'None']);
  await expect(cseRow(page, away).locator('td, th')).toHaveText([
    'G1 VehicleSafe',
    'BSn1 BrakeTestReport Away, from Braking',
    'Supports',
    'None',
    'BSn1 (away, from BrakingInterface)',
  ]);
  await expect(cseRow(page, through).getByTestId('cse-away')).toHaveText('Away, from BrakingInterface');
  await expect(cseRow(page, own).getByTestId('cse-away')).toHaveCount(0);
  // Choosing it selects the away solution's line, in the vehicle module.
  await cseRow(page, through).click();
  await expect.poll(() => selected(page)).toBe('ev_vehicle G1 away_solution_interface');

  // Kept on for the user: its tab, in Japanese.
  await opened(page, MODULAR, '&lang=ja');
  await page.getByRole('tab', { name: '主張と証拠' }).click();
  await expect(page.getByTestId('cse-panel')).toBeVisible();
  await expect(cseRow(page, away, '主張と証拠').getByTestId('cse-away')).toHaveText('外部（Braking から）');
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
