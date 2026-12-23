// Filing review findings (milestone 4, step 1, G3; FI7, FI8, FI10): from
// Element Properties' Review section, from a pre-check candidate, and from a
// guideline in the Guidelines tab; the picker by pass, one guideline chosen
// (D1 of the SCCG 0.12 plan); the finding listed on its node and as a
// warning in the Problems list.

import { expect, test, type Page } from '@playwright/test';
import { copies } from './recovery-copies';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const section = (page: Page) => page.getByTestId('element-review');
const dialog = (page: Page) => page.getByRole('dialog');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** The guideline radio whose label starts with `id`. DATUM's label covers the whole row, so it takes the press: `force`, or Playwright waits for it to go. */
const guideline = (page: Page, id: string) => dialog(page).getByRole('radio', { name: new RegExp(`^${id.replace('.', '\\.')} `) });

test('a finding filed from Element Properties is listed on its node and in the Problems list', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await section(page).getByRole('group', { name: 'By hand' }).getByRole('button', { name: 'New finding…' }).click();
  await expect(dialog(page)).toContainText('File a finding on Goal G3');
  // The claim profile's four passes; File waits for a guideline and a problem.
  const passes = page.getByTestId('finding-picker').getByRole('group');
  await expect(passes).toHaveCount(4);
  // The picker is named by its profile, a label seen, not a sentence (DF1).
  await expect(page.getByTestId('finding-picker').getByRole('radiogroup')).toHaveAccessibleName('Guidelines of Claim review');
  await expect(page.getByTestId('finding-picker').getByText('Guidelines of Claim review')).toBeVisible();
  const file = page.getByTestId('finding-file');
  await expect(file).toHaveAttribute('aria-disabled', 'true');
  await expect(file).toHaveAccessibleDescription('Choose a guideline.');
  // Typing finds a guideline; when nothing is found, it says so, and what follows the list stays where it is.
  const problemAt = await page.getByTestId('finding-problem').boundingBox();
  await page.getByTestId('finding-search').fill('zzz');
  await expect(page.getByTestId('finding-picker').getByText('No guideline matches “zzz”.')).toBeVisible();
  expect(await page.getByTestId('finding-problem').boundingBox()).toEqual(problemAt);
  await page.getByTestId('finding-search').fill('CL.1');
  await expect(guideline(page, 'CL.1')).toBeVisible();
  await guideline(page, 'CL.1').check({ force: true });
  await page.getByTestId('finding-search').fill('');
  // One guideline (D1): another, in any pass, takes its place; each pass
  // stays open, named by the pass alone.
  await expect(passes.nth(1)).toHaveAccessibleName('Structure');
  await guideline(page, 'AR.1').check({ force: true });
  await expect(dialog(page).getByRole('radio', { checked: true })).toHaveCount(1);
  await expect(guideline(page, 'CL.1')).not.toBeChecked();
  // The arrow keys move the one choice, as in any radio group.
  await guideline(page, 'AR.1').focus();
  await page.keyboard.press('ArrowUp');
  await expect(guideline(page, 'RD.5')).toBeChecked();
  await guideline(page, 'CL.1').check({ force: true });
  await expect(dialog(page).getByRole('radio', { checked: true })).toHaveCount(1);
  await expect(file).toHaveAccessibleDescription('Say what is wrong.');
  await page.getByTestId('finding-problem').fill('“Mitigated” says nothing of how far.');
  await expect(file).not.toHaveAttribute('aria-disabled', 'true');
  await expect(file).toHaveAccessibleDescription('');
  await file.click();
  await expect(dialog(page)).toHaveCount(0);

  const findings = page.getByTestId('element-review-findings');
  await expect(findings).toContainText('Findings (1)');
  await expect(findings).toContainText('F1');
  await expect(findings.getByRole('button', { name: 'CL.1' })).toBeVisible();
  // A warning in the Review source, and its count in the status bar.
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 1 warning');
  await page.getByTestId('problem-counts').click();
  const row = page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'Finding F1 on Goal G3' });
  await expect(row).toContainText('“Mitigated” says nothing of how far.');
  // Filing is not an edit of the document.
  expect((await hook(page))?.revision).toBe(1);
});

test('the guideline chosen is in sight in the list: chosen by a kind of doubt, and once a search is cleared (#1460)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await section(page).getByRole('group', { name: 'By hand' }).getByRole('button', { name: 'New finding…' }).click();
  await expect(guideline(page, 'CL.1')).toBeInViewport();
  await expect(guideline(page, 'SU.1')).not.toBeInViewport();
  // A challenge cites SU.1, far down the list.
  await page.getByTestId('finding-doubt').getByRole('button').first().click();
  await page.getByRole('option', { name: /^Rebutting/ }).click();
  await expect(guideline(page, 'SU.1')).toBeChecked();
  await expect(guideline(page, 'SU.1')).toBeInViewport({ ratio: 1 });
  // A search shows what it finds; one that finds nothing says so, also beside the one chosen.
  const search = page.getByTestId('finding-search');
  await search.fill('CL.1');
  await expect(guideline(page, 'CL.1')).toBeInViewport();
  await search.fill('zzz');
  await expect(page.getByTestId('finding-picker').getByRole('radio')).toHaveCount(1);
  await expect(page.getByTestId('finding-picker').getByRole('radiogroup')).toContainText('No guideline matches “zzz”.');
  await expect(page.getByTestId('finding-search-status')).toHaveText('No guideline matches “zzz”.');
  await search.fill('');
  await expect(guideline(page, 'SU.1')).toBeInViewport({ ratio: 1 });
});

test('a candidate is filed as a finding with its guideline and words', async ({ page }) => {
  await opened(page);
  await select(page, /\bSn2( ?[,、]|$)/, 'Sn2');
  const candidates = page.getByTestId('element-sccg-candidates');
  // Its words name neither the node selected nor the guideline under them (#1119).
  const words = (await candidates.getByTestId('element-candidate-summary').first().textContent()) ?? '';
  expect(words).toMatch(/^[A-Z][^:]*\.$/);
  expect(words).not.toMatch(/Sn2|candidate|EV\.\d/);
  await candidates.getByRole('button', { name: 'New finding…' }).first().click();
  await expect(dialog(page)).toContainText('File a finding on Solution Sn2');
  const chosen = dialog(page).getByRole('radio', { checked: true });
  await expect(chosen).toHaveCount(1);
  // The finding starts from the same words.
  await expect(page.getByTestId('finding-problem')).toHaveValue(words);
  // The guideline's published repair can be copied into the repair.
  const repairs = page.getByTestId('finding-repairs');
  await repairs.getByRole('button', { name: 'Use' }).first().click();
  await expect(page.getByTestId('finding-repair')).not.toHaveValue('');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('element-review-findings')).toContainText('F1');
});

// #1150: a candidate an open finding already answers says so in place of
// its button, and the focus the button had goes there, so it is not filed twice.
test('a candidate filed says which finding answers it, in place of New finding…', async ({ page }) => {
  await opened(page);
  await select(page, /\bSn2( ?[,、]|$)/, 'Sn2');
  const candidates = page.getByTestId('element-sccg-candidates');
  const first = candidates.getByRole('listitem').first();
  const guideline = (await first.getByTestId('element-candidate-marks').textContent()) ?? '';
  expect(guideline).toMatch(/^EV\.\d+$/);
  await first.getByRole('button', { name: 'New finding…' }).click();
  await page.getByTestId('finding-file').click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.getByTestId('element-review-findings')).toContainText('F1');
  await expect(first.getByTestId('element-candidate-filed')).toHaveText('Filed as F1');
  await expect(first.getByRole('button', { name: 'New finding…' })).toHaveCount(0);
  // Its words and its guideline stay.
  await expect(first.getByTestId('element-candidate-marks')).toHaveText(guideline);
  await expect(first.getByTestId('element-candidate-filed')).toBeFocused();
});

test('a guideline of the selected node’s profile is filed from the Guidelines tab', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await page.getByRole('tree', { name: 'Guidelines' }).getByRole('treeitem', { name: /^CL\.1 / }).click();
  await page.getByTestId('guideline-file').click();
  await expect(dialog(page)).toContainText('File a finding on Goal G2');
  await expect(guideline(page, 'CL.1')).toBeChecked();
  await page.getByTestId('finding-problem').fill('“Mitigated” is not a measurable property.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('element-review-findings')).toContainText('CL.1');
  // CL.1 is not a guideline of the evidence profile: with a Solution
  // selected, its page offers no filing.
  await select(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await page.getByRole('tree', { name: 'Guidelines' }).getByRole('treeitem', { name: /^CL\.1 / }).click();
  await expect(page.getByTestId('guideline-file')).toHaveCount(0);
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await section(page).getByRole('group', { name: '手動' }).getByRole('button', { name: '新しい指摘…' }).click();
  await expect(dialog(page)).toContainText('ゴール G3 に指摘を記録');
  await guideline(page, 'CL.1').check({ force: true });
  await page.getByTestId('finding-problem').fill('範囲が曖昧です。');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('element-review-findings')).toContainText('指摘（1 件）');
});

test('a finding alone is kept by the recovery copy, and restored with it (FI12)', async ({ page, context }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await section(page).getByRole('group', { name: 'By hand' }).getByRole('button', { name: 'New finding…' }).click();
  await guideline(page, 'CL.1').check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  // No change of the document: the copy is for the finding.
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await page.close({ runBeforeUnload: false });

  const again = await context.newPage();
  await opened(again);
  await expect(again.getByRole('alertdialog')).toBeVisible();
  await again.getByTestId('recovery-restore').click();
  await select(again, /\bG3( ?[,、]|$)/, 'G3');
  await expect(again.getByTestId('element-review-findings')).toContainText('F1');
  await expect(again.getByTestId('problem-counts')).toHaveText('0 errors, 1 warning');
  expect((await hook(again)).revision).toBe(1);
});
